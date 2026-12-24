use crate::ids::WILD_EVOCATION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Wild Evocation: At the beginning of each player's upkeep, that player reveals a card at random from their hand. If it's a land card, the player puts it onto the battlefield. Otherwise, the player casts it without paying its mana cost if able.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WILD_EVOCATION, "Wild Evocation", "{5}{R}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::seq(vec![
                Effect::ChooseAtRandom {
                    among: Objects::Matching(ObjectFilter::card_in_hand().triggering_player_controls()),
                    filter: ObjectFilter::card_in_hand(),
                    count: 1,
                }.named("chosen"),
                // Rule 701.20a.
                Effect::Reveal(Objects::named("chosen")).named("revealed"),
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::named("revealed"),
                        filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
                    },
                    // Rule 608.2c: that player puts it there.
Effect::performed_by(PlayerRef::ThatPlayer, Effect::PutOntoBattlefield {
                        what: Objects::named("revealed"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }),
                    // Rules 608.2g, 118.8c.
                    Effect::CastIfAble {
less: 0,
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        spell_max_mana_value: None,
                        spells: None,
                        what: Objects::named("revealed"),
                        player: PlayerRef::Triggering,
                        free: true,
                        optional: false,
                        exiled_instead_of_graveyard: false,
                        cost: None,
                    },
                ),
            ]),
        )
        .with_text("At the beginning of each player's upkeep, that player reveals a card at random from their hand. If it's a land card, the player puts it onto the battlefield. Otherwise, the player casts it without paying its mana cost if able."),
    )
}
