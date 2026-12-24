use crate::helpers::*;
use crate::ids::DEATHBONNET_SPROUT_DEATHBONNET_HULK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

use mtg_engine_core::mana::Color;
// Deathbonnet Sprout: At the beginning of your upkeep, mill a card. Then if there are three or more creature cards in your graveyard, transform this creature.
// // Deathbonnet Hulk: At the beginning of your upkeep, you may exile a card from a graveyard. If a creature card was exiled this way, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHBONNET_SPROUT_DEATHBONNET_HULK,
        "Deathbonnet Sprout",
        "{G}",
        &["Fungus"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(creature_card_in_your_graveyard()),
                        n: 3,
                    },
                    Effect::Transform(Objects::This),
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, mill a card. Then if there are three or more creature cards in your graveyard, transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            DEATHBONNET_SPROUT_DEATHBONNET_HULK,
            "Deathbonnet Hulk",
            "",
            &["Fungus", "Horror"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_graveyard(),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }.named("chosen"),
                    Effect::exile(Objects::named("chosen")).named("exiled"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("exiled"),
                            filter: ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(CardType::Creature),
                        },
                        Effect::plus_one_counters_on_self(1),
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, you may exile a card from a graveyard. If a creature card was exiled this way, put a +1/+1 counter on this creature."),
        ),
    )
}
