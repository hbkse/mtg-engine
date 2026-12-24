use crate::helpers::*;
use crate::ids::MIRROR_MOCKERY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Mirror Mockery: Enchant creature
// Whenever enchanted creature attacks, you may create a token that's a copy of that creature. Exile that token at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::aura(MIRROR_MOCKERY, "Mirror Mockery", "{1}{U}", ObjectFilter::creature()).with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    token_copy(Objects::Triggering, Default::default()).named("created"),
                    Effect::Delayed {
                        at: DelayedAt::EndOfCombat,
                        effect: Box::new(Effect::exile(Objects::named("created"))),
                        targets: vec![],
                        this_turn: false,
                    },
                ])),
            },
        )
        .with_text("Whenever enchanted creature attacks, you may create a token that's a copy of that creature. Exile that token at end of combat."),
    )
}
