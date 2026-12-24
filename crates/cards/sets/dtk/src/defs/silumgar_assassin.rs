use crate::helpers::*;
use crate::ids::SILUMGAR_ASSASSIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Silumgar Assassin: Creatures with power greater than this creature's power can't block it.
// Megamorph {2}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
// When this creature is turned face up, destroy target creature with power 3 or less an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SILUMGAR_ASSASSIN, "Silumgar Assassin", "{1}{B}", &["Human", "Assassin"], 2, 1)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        // Rule 509.1b: power greater than this creature's power, as it is now.
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power_amount(Amount::Plus(
            Box::new(Amount::Quantity { of: Objects::This, what: Quantity::Power }),
            1,
        ))),
    }))
    .with_ability(Ability::megamorph("{2}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::object(opponents_creature().max_power(3))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature is turned face up, destroy target creature with power 3 or less an opponent controls."),
    )
}
