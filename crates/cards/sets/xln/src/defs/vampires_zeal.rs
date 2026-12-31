use crate::ids::VAMPIRES_ZEAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vampire's Zeal: Target creature gets +2/+2 until end of turn. If it's a Vampire, it gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VAMPIRES_ZEAL, "Vampire's Zeal", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature())],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent().subtype("Vampire"),
                },
                Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            ),
        ]),
    )
}
