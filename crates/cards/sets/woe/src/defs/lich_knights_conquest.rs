use crate::helpers::*;
use crate::ids::LICH_KNIGHTS_CONQUEST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Lich-Knights' Conquest: Sacrifice any number of artifacts, enchantments, and/or tokens. Return that many creature cards from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LICH_KNIGHTS_CONQUEST, "Lich-Knights' Conquest", "{4}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::choose_any_number(
                PlayerRef::Controller,
                ObjectFilter::permanent()
                    .any_of(vec![
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                        ObjectFilter::permanent().with_type(CardType::Enchantment),
                        ObjectFilter::permanent().token(true),
                    ])
                    .you_control(),
            )
            .named("chosen"),
            Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
            // "That many": the number sacrificed.
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                // A sacrificed token is no card (111.1).
                filter: creature_card_in_your_graveyard().token(false),
                count: Amount::named("sacrificed"),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("picked"),
            Effect::PutOntoBattlefield {
                what: Objects::named("picked"),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        ]),
    )
}
