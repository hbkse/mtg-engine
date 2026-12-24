use crate::helpers::*;
use crate::ids::SILVERGILL_DOUSER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Silvergill Douser: {T}: Target creature gets -X/-0 until end of turn, where X is the number of Merfolk and/or Faeries you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVERGILL_DOUSER,
        "Silvergill Douser",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                // Rule 608.2h: counted as it resolves; a Merfolk Faerie
                // counts once (one "either" predicate).
                power: Amount::Scaled(
                    Box::new(count(
                        ObjectFilter::permanent()
                            .subtype("Merfolk")
                            .subtype("Faerie")
                            .you_control(),
                    )),
                    -1,
                ),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{T}: Target creature gets -X/-0 until end of turn, where X is the number of Merfolk and/or Faeries you control."),
    )
}
