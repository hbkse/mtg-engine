use crate::helpers::*;
use crate::ids::KOROZDA_GORGON;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Korozda Gorgon: Deathtouch
// {2}, Remove a +1/+1 counter from a creature you control: Target creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KOROZDA_GORGON, "Korozda Gorgon", "{3}{B}{G}", &["Gorgon"], 2, 5).with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::remove_counters_from(creatures_you_control(), CounterKind::PlusOnePlusOne, 1),
                ],
                vec![TargetSpec::creature()],
                Effect::pump(0, -1, -1),
            )
            .with_text("{2}, Remove a +1/+1 counter from a creature you control: Target creature gets -1/-1 until end of turn."),
        )
}
