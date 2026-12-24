use crate::helpers::*;
use crate::ids::ROUGH_RHINO_CAVALRY;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Rough Rhino Cavalry: Firebending 2 (Whenever this creature attacks, add {R}{R}. This mana lasts until end of combat.)
// Exhaust — {8}: Put two +1/+1 counters on this creature. It gains trample until end of turn. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROUGH_RHINO_CAVALRY,
        "Rough Rhino Cavalry",
        "{4}{R}",
        &["Human", "Mercenary"],
        5,
        5,
    )
    .with_ability(Ability::firebending(2))
    .with_ability(
        Ability::exhaust(
            vec![mana("{8}")],
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(2),
                Effect::gain_keyword(Objects::This, Trample),
            ]),
            false,
        )
        .with_text("Exhaust — {8}: Put two +1/+1 counters on this creature. It gains trample until end of turn."),
    )
}
