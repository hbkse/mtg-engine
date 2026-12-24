use crate::helpers::*;
use crate::ids::SUMMON_IXION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Summon: Ixion: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Aerospark — Exile target creature an opponent controls until this Saga leaves the battlefield.
// II, III — Put a +1/+1 counter on each of up to two target creatures you control. You gain 2 life.
// First strike
pub fn card() -> CardDefinition {
    CardDefinition::saga(SUMMON_IXION, "Summon: Ixion", "{2}{W}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Unicorn"])
        .with_pt(3, 3)
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(opponents_creature())],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("I — Aerospark — Exile target creature an opponent controls until this Saga leaves the battlefield."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3],
                vec![TargetSpec::creature().you_control().up_to(Amount::Fixed(2))],
                Effect::seq(vec![
                    plus_one_counter_on(Objects::EachTarget),
                    Effect::gain_life(2),
                ]),
            )
            .with_text("II, III — Put a +1/+1 counter on each of up to two target creatures you control. You gain 2 life."),
        )
        .with_keywords(&[Keyword::FirstStrike])
}
