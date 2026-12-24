use crate::helpers::*;
use crate::ids::WEDDING_ANNOUNCEMENT_WEDDING_FESTIVITY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;

// Wedding Announcement: At the beginning of your end step, put an invitation counter on this enchantment. If you attacked with two or more creatures this turn, draw a card. Otherwise, create a 1/1 white Human creature token. Then if this enchantment has three or more invitation counters on it, transform it.
// // Wedding Festivity: Creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    let invitation = || CounterKind::Named("invitation".to_string());
    CardDefinition::enchantment(
        WEDDING_ANNOUNCEMENT_WEDDING_FESTIVITY,
        "Wedding Announcement",
        "{2}{W}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, invitation(), 1),
                Effect::if_else(
                    Condition::attacked_with_creatures_this_turn(2),
                    Effect::draw(1),
                    Effect::create_tokens(token("vow", token_ids::HUMAN_1_1_WHITE), 1),
                ),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(invitation()),
                        },
                        n: 3,
                    },
                    Effect::Transform(Objects::This),
                ),
            ]),
        )
        .with_text("At the beginning of your end step, put an invitation counter on this enchantment. If you attacked with two or more creatures this turn, draw a card. Otherwise, create a 1/1 white Human creature token. Then if this enchantment has three or more invitation counters on it, transform it."),
    )
    .with_back_face(
        CardDefinition::enchantment(
            WEDDING_ANNOUNCEMENT_WEDDING_FESTIVITY,
            "Wedding Festivity",
            "",
        )
        .with_color_indicator(&[Color::White])
        .with_ability(Ability::anthem(creatures_you_control(), 1, 1)),
    )
}
