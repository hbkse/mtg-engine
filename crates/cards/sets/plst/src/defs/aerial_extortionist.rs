use crate::helpers::*;
use crate::ids::AERIAL_EXTORTIONIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aerial Extortionist: Flying
// Whenever this creature enters or deals combat damage to a player, exile up to one target nonland permanent. For as long as that card remains exiled, its owner may cast it.
// Whenever another player casts a spell from anywhere other than their hand, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AERIAL_EXTORTIONIST,
        "Aerial Extortionist",
        "{3}{W}{W}",
        &["Bird", "Soldier"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::this_deals_combat_damage_to_player(),
            ]),
            vec![TargetSpec::object(nonland_permanent()).optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms {
                        player: Some(PlayerRef::OwnerOfTarget(0)),
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("Whenever this creature enters or deals combat damage to a player, exile up to one target nonland permanent. For as long as that card remains exiled, its owner may cast it."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell().not_cast_from_hand()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever another player casts a spell from anywhere other than their hand, draw a card."),
    )
}
