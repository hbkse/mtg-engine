use crate::helpers::*;
use crate::ids::TOMBSTONE_STAIRWELL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Tombstone Stairwell: Cumulative upkeep {1}{B} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// At the beginning of each upkeep, if this enchantment is on the battlefield, each player creates a 2/2 black Zombie creature token with haste named Tombspawn for each creature card in their graveyard.
// At the beginning of each end step and when this enchantment leaves the battlefield, destroy all tokens created with this enchantment. They can't be regenerated.
pub fn card() -> CardDefinition {
    // Scryfall has no token card for it.
    CardDefinition::enchantment(TOMBSTONE_STAIRWELL, "Tombstone Stairwell", "{2}{B}{B}")
        .with_supertype(Supertype::World)
        .with_ability(Ability::cumulative_upkeep("{1}{B}"))
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                Condition::this_on_battlefield(),
                vec![],
                Effect::ForEachPlayer { players: PlayerRef::EachPlayer, effect: Box::new(Effect::seq(vec![
                    Effect::CreateTokens {
                        player: PlayerRef::ThatPlayer,
                        token: Box::new(
                            CardDefinition::creature_token(
                                "Tombspawn",
                                &[Color::Black],
                                &["Zombie"],
                                2,
                                2,
                            )
                            .with_keywords(&[Keyword::Haste]),
                        ),
                        count: count(
                            ObjectFilter::card_in_graveyard()
                                .with_type(CardType::Creature)
                                .owned_by(ControllerFilter::ThatPlayer),
                        ),
                        tapped: false,
                        counters: vec![],
                        attached_to: None,
                    }
                    .named("created"),
                    Effect::Link(Objects::named("created")),
                ]))},
            )
            .with_text("At the beginning of each upkeep, if this enchantment is on the battlefield, each player creates a 2/2 black Zombie creature token with haste named Tombspawn for each creature card in their graveyard."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::step_begins(Step::End, Who::Any),
                    Trigger::this_leaves(),
                ]),
                vec![],
                Effect::destroy_no_regeneration(Objects::LinkedToThis),
            )
            .with_text("At the beginning of each end step and when this enchantment leaves the battlefield, destroy all tokens created with this enchantment. They can't be regenerated."),
        )
}
