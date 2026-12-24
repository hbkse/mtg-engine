use crate::helpers::*;
use crate::ids::SORIN_LORD_OF_INNISTRAD;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sorin, Lord of Innistrad: +1: Create a 1/1 black Vampire creature token with lifelink.
// −2: You get an emblem with "Creatures you control get +1/+0."
// −6: Destroy up to three target creatures and/or other planeswalkers. Return each card put into a graveyard this way to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(SORIN_LORD_OF_INNISTRAD, "Sorin, Lord of Innistrad", "{2}{W}{B}", "Sorin", 3)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::create_tokens(token("dka", token_ids::VAMPIRE_1_1_BLACK_LIFELINK), 1),
            )
            .with_text("+1: Create a 1/1 black Vampire creature token with lifelink."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![],
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::anthem(creatures_you_control(), 1, 0)],
                },
            )
            .with_text("−2: You get an emblem with \"Creatures you control get +1/+0.\""),
        )
        .with_ability(
            Ability::loyalty(
                -6,
                vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::creature(),
                    ObjectFilter::permanent()
                        .with_type(CardType::Planeswalker)
                        .other(),
                ]))
                .up_to(Amount::Fixed(3))],
                Effect::seq(vec![
                    Effect::Destroy(Objects::EachTarget).named("destroyed"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("destroyed"),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: Some(PlayerRef::Controller),
                        attached_to: None,
                    },
                ]),
            )
            .with_text("−6: Destroy up to three target creatures and/or other planeswalkers. Return each card put into a graveyard this way to the battlefield under your control."),
        )
}
