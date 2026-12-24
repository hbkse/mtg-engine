use crate::helpers::*;
use crate::ids::JAWS_RELENTLESS_PREDATOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Jaws, Relentless Predator: Trample, haste
// Whenever Jaws deals combat damage to a player, create that many Blood tokens. (They're artifacts with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
// Whenever a noncreature artifact is sacrificed or destroyed, Jaws deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    let artifact = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .not_type(CardType::Creature)
    };
    CardDefinition::creature(JAWS_RELENTLESS_PREDATOR, "Jaws, Relentless Predator", "{3}{R}{R}", &["Shark"], 5, 5)
        .legendary()
        .with_keywords(&[Keyword::Trample, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                create_blood(Amount::EventAmount),
            )
            .with_text("Whenever Jaws deals combat damage to a player, create that many Blood tokens."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::sacrificed(artifact()),
                    Trigger::On(EventFilter::new(EventKind::Destroyed).object(artifact())),
                ]),
                vec![],
                damage_each_opponent(1),
            )
            .with_text("Whenever a noncreature artifact is sacrificed or destroyed, Jaws deals 1 damage to each opponent."),
        )
}
