use crate::ids::SHARK_SHREDDER_KILLER_CLONE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shark Shredder, Killer Clone: Sneak {3}{B}{B}
// First strike
// Whenever Shark Shredder deals combat damage to a player, put up to one target creature card from that player's graveyard onto the battlefield under your control. It enters tapped and attacking that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHARK_SHREDDER_KILLER_CLONE,
        "Shark Shredder, Killer Clone",
        "{2}{B}{B}",
        &["Shark", "Octopus", "Ninja"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::sneak("{3}{B}{B}"))
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(Creature)
                    .triggering_player_controls(),
            )
            .optional()],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }.named("entered"),
                // Rule 508.4: put onto the battlefield attacking.
                Effect::PutIntoCombatAttackingPlayer {
                    what: Objects::named("entered"),
                    player: PlayerRef::Triggering,
                },
            ]),
        )
        .with_text("Whenever Shark Shredder deals combat damage to a player, put up to one target creature card from that player's graveyard onto the battlefield under your control. It enters tapped and attacking that player."),
    )
}
