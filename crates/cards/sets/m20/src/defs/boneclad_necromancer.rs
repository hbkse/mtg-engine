use crate::helpers::*;
use crate::ids::BONECLAD_NECROMANCER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Boneclad Necromancer: When this creature enters, you may exile target creature card from a graveyard. If you do, create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONECLAD_NECROMANCER,
        "Boneclad Necromancer",
        "{3}{B}{B}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(Creature),
            )],
            // The target is still legal as it resolves (608.2b), so
            // choosing to exile it exiles it.
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    Effect::create_tokens(token("m20", token_ids::ZOMBIE_2_2_BLACK), 1),
                ])),
            },
        )
        .with_text("When this creature enters, you may exile target creature card from a graveyard. If you do, create a 2/2 black Zombie creature token."),
    )
}
