use crate::helpers::*;
use crate::ids::SCROLL_OF_ISILDUR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scroll of Isildur: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Gain control of up to one target artifact for as long as you control this Saga. The Ring tempts you.
// II — Tap up to two target creatures. Put a stun counter on each of them.
// III — Draw a card for each tapped creature target opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::saga(SCROLL_OF_ISILDUR, "Scroll of Isildur", "{2}{U}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![
                    TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))
                        .optional(),
                ],
                Effect::seq(vec![
                    // Rule 611.2b: nothing if you don't control the Saga by now.
                    Effect::ForAsLongAs {
                        condition: ForAsLongAs::YouControlSource,
                        effect: Box::new(Effect::GainControl {
                            what: Objects::Target(0),
                            player: PlayerRef::Controller,
                            until_end_of_turn: true,
                        }),
                    },
                    Effect::ring_tempts_you(),
                ]),
            )
            .with_text("I — Gain control of up to one target artifact for as long as you control this Saga. The Ring tempts you."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
                tap_and_stun(Objects::EachTarget),
            )
            .with_text("II — Tap up to two target creatures. Put a stun counter on each of them."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::opponent()],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: count(
                        ObjectFilter::creature()
                            .tapped(true)
                            .controlled_by_target(0),
                    ),
                },
            )
            .with_text("III — Draw a card for each tapped creature target opponent controls."),
        )
}
