//! UN-2: the basic word `measure` and the `dimension` line of a field description.
//!
//! Pattern: Specification (rules of `FieldDescription::dimension`: validate, narrows, wire; the `currency` entry has no rate).
#![cfg(feature = "conformance")]

use capnp::message::Builder;
use fs_kernel_types::kit::currency::currency_dimension;
use fs_kernel_types::kit::quantity::{QuantityRule, run};
use fs_kernel_types::types_capnp::type_catalog;
use fs_kernel_types::{
    BasicRules, BasicType, CheckedName, Decimal, DescriptionProblem as P, DimensionName,
    Dimensions, FieldDescription, Measure, QuantityProblem, TypeDescription, TypeRegistry, UnitRef,
    UnitTable, Widening,
};

fn dim(name: &str) -> DimensionName {
    DimensionName::parse(name).unwrap()
}

fn measure(dimension: Option<&str>) -> FieldDescription {
    let f = FieldDescription::new("x", BasicType::Measure).label("t.x");
    dimension.map_or(f.clone(), |d| f.dimension(dim(d)))
}

fn thing(f: FieldDescription) -> TypeDescription {
    TypeDescription::new("Thing", "p", "s", "thing").field(f)
}

#[test]
fn the_basic_word_measure_checks_number_and_unit() {
    let rules = BasicRules::standard();
    let check = |t: &str| rules.check(BasicType::Measure, t, &[]);
    assert_eq!(check(" 12.50   iso4217:EUR ").unwrap(), "12.50 iso4217:EUR");
    assert_eq!(check("500 ucum:g").unwrap(), "500 ucum:g");
    assert!(check("500").is_err(), "no unit");
    assert!(check("abc ucum:g").is_err(), "no number");
    assert!(check("5 kg").is_err(), "a bare word is no unit of a list");
}

#[test]
fn a_dimension_is_only_allowed_on_a_measure_field() {
    assert_eq!(thing(measure(Some("mass"))).validate(), Ok(()));
    assert_eq!(thing(measure(None)).validate(), Ok(()));
    let text = FieldDescription::new("x", BasicType::Text)
        .label("t.x")
        .dimension(dim("mass"));
    assert_eq!(
        thing(text).validate(),
        Err(P::DimensionOnNonMeasure("Thing.x".into()))
    );
}

#[test]
fn a_child_may_add_a_dimension_but_never_change_or_drop_it() {
    let narrows = |child: &FieldDescription, parent: &FieldDescription| child.narrows(parent);
    assert_eq!(narrows(&measure(Some("mass")), &measure(None)), Ok(()));
    assert_eq!(
        narrows(&measure(Some("mass")), &measure(Some("mass"))),
        Ok(())
    );
    assert_eq!(
        narrows(&measure(Some("length")), &measure(Some("mass"))),
        Err(Widening::DimensionChanged)
    );
    assert_eq!(
        narrows(&measure(None), &measure(Some("mass"))),
        Err(Widening::DimensionDropped)
    );
    assert_eq!(Widening::DimensionChanged.code(), "dimension-changed");
    assert_eq!(Widening::DimensionDropped.code(), "dimension-dropped");
}

fn wire(t: &TypeDescription) -> Builder<capnp::message::HeapAllocator> {
    let mut msg = Builder::new_default();
    let mut list = msg
        .init_root::<type_catalog::describe_results::Builder<'_>>()
        .init_types(1);
    t.write(list.reborrow().get(0));
    msg
}

fn read(msg: &Builder<capnp::message::HeapAllocator>) -> Result<TypeRegistry, capnp::Error> {
    TypeRegistry::read(
        msg.get_root_as_reader::<type_catalog::describe_results::Reader<'_>>()?
            .get_types()?,
    )
}

#[test]
fn the_dimension_travels_on_the_wire_and_a_bad_name_is_refused() {
    let t = thing(measure(Some("mass")));
    let back = read(&wire(&t)).unwrap();
    assert_eq!(back.get("Thing"), Some(&t));
    let free = thing(measure(None));
    assert_eq!(read(&wire(&free)).unwrap().get("Thing"), Some(&free));
    // Fail closed: a name that is no DimensionName is an error, never a free unit.
    let mut msg = wire(&t);
    msg.get_root::<type_catalog::describe_results::Builder<'_>>()
        .unwrap()
        .get_types()
        .unwrap()
        .get(0)
        .get_fields()
        .unwrap()
        .get(0)
        .set_dimension("Not A Name");
    assert!(read(&msg).is_err());
}

struct NoTable;
impl UnitTable for NoTable {
    fn parse(&self, t: &str) -> Result<fs_kernel_types::UcumCode, QuantityProblem> {
        Ok(fs_kernel_types::UcumCode::parse(t)?)
    }
    fn factor(
        &self,
        c: &fs_kernel_types::UcumCode,
    ) -> Result<fs_kernel_types::UnitFactor, QuantityProblem> {
        Err(QuantityProblem::UnknownUnit(c.clone()))
    }
}

fn currencies() -> fs_kernel_types::Dimension {
    currency_dimension(&["EUR", "USD"]).unwrap()
}

fn money(d: &fs_kernel_types::Dimension, value: i64, code: &str) -> fs_kernel_types::Quantity {
    let unit = UnitRef::parse(&format!("iso4217:{code}")).unwrap();
    d.admit(Measure::new(Decimal::from_i64(value), unit))
        .unwrap()
}

#[test]
fn two_currencies_in_one_sum_or_conversion_are_refused_with_no_rate() {
    let d = currencies();
    let (eur, usd) = (money(&d, 10, "EUR"), money(&d, 20, "USD"));
    let no_rate = |r: Result<_, QuantityProblem>| {
        matches!(
            r.map(|_: fs_kernel_types::Quantity| ()),
            Err(QuantityProblem::NoRate { .. })
        )
    };
    assert!(no_rate(eur.sum(&usd)));
    assert!(no_rate(eur.convert(&usd.measure().unit)));
    assert!(matches!(
        eur.compare(&usd),
        Err(QuantityProblem::NoRate { .. })
    ));
    let total = eur.sum(&money(&d, 5, "EUR")).unwrap();
    assert_eq!(total.measure().to_parts().0, "15");
}

#[test]
fn k6_the_kit_row_is_green_for_the_currency_entry() {
    let mut all = Dimensions::new();
    all.insert(currencies()).unwrap();
    let faults = run(&all, &NoTable);
    assert!(
        faults.iter().all(|f| f.rule != QuantityRule::NoRate),
        "{faults:?}"
    );
    assert_eq!(faults, vec![]);
}

#[test]
fn a_unit_of_our_own_in_the_money_dimension_has_no_rate_to_a_currency() {
    use fs_kernel_types::{Dimension, Rounding, ScaleName, UnitFactor};
    let name = dim("currency");
    let one = || fs_kernel_types::Exact::ratio(1, 1).unwrap();
    let zero = || fs_kernel_types::Exact::ratio(0, 1).unwrap();
    let factor = || UnitFactor::new(name.clone(), one(), zero()).unwrap();
    let hour = UnitRef::parse("https://example.org/units/time-bank-hour").unwrap();
    let eur = UnitRef::parse("iso4217:EUR").unwrap();
    let money = Dimension::new(
        name.clone(),
        ScaleName::Linear,
        Rounding::HalfEven,
        vec![(eur.clone(), factor()), (hour.clone(), factor())],
    )
    .unwrap();
    let ten = |unit: &UnitRef| {
        money
            .admit(Measure::new(Decimal::from_i64(10), unit.clone()))
            .unwrap()
    };
    let (euros, hours) = (ten(&eur), ten(&hour));
    assert!(matches!(
        euros.convert(&hour),
        Err(QuantityProblem::NoRate { .. })
    ));
    assert!(matches!(
        euros.sum(&hours),
        Err(QuantityProblem::NoRate { .. })
    ));
    assert!(matches!(
        hours.compare(&euros),
        Err(QuantityProblem::NoRate { .. })
    ));
    let mut all = Dimensions::new();
    all.insert(money).unwrap();
    assert_eq!(run(&all, &NoTable), vec![]);
    // A UCUM unit is never money.
    let gram = UnitRef::parse("ucum:g").unwrap();
    assert!(matches!(
        Dimension::new(
            name.clone(),
            ScaleName::Linear,
            Rounding::HalfEven,
            vec![(gram, factor())]
        ),
        Err(QuantityProblem::WrongDimension { .. })
    ));
}
