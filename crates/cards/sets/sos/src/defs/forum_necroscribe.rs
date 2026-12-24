use crate::helpers::*;
use crate::ids::FORUM_NECROSCRIBE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Forum Necroscribe: Ward—Discard a card.
// Repartee — Whenever you cast an instant or sorcery spell that targets a creature, return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FORUM_NECROSCRIBE, "Forum Necroscribe", "{5}{B}", &["Troll", "Warlock"], 5, 4)
        .with_ability(Ability::ward_with(ResolutionCost::Discard { count: 1 }, "Discard a card."))
        .with_ability(
            Ability::triggered(
                repartee(),
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("Repartee — Whenever you cast an instant or sorcery spell that targets a creature, return target creature card from your graveyard to the battlefield."),
        )
}
