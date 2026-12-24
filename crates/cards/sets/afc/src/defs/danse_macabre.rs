use crate::ids::DANSE_MACABRE;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Danse Macabre: Each player sacrifices a nontoken creature of their choice. Roll a d20 and add the toughness of the creature you sacrificed this way.
// 1—14 | Return a creature card put into a graveyard this way to the battlefield under your control.
// 15+ | Return up to two creature cards put into graveyards this way to the battlefield under your control.
pub fn card() -> CardDefinition {
    // "Creature cards put into graveyards this way", whoever's they are.
    let return_cards = |n: i32, up_to: bool| {
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .among(Objects::named("sacrificed")),
                count: Amount::Fixed(n),
                add_to_chosen: false,
                per_type: false,
                up_to,
                together: vec![],
            }
            .named("chosen"),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                under: Some(PlayerRef::Controller),
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ])
    };
    CardDefinition::sorcery(DANSE_MACABRE, "Danse Macabre", "{3}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::creature().token(false),
                count: Amount::Fixed(1),
            }
            .named("sacrificed"),
            // Rules 706.2 / 706.3a.
            Effect::roll_die(
                20,
                vec![
                    (1, 14, return_cards(1, false)),
                    (15, i32::MAX, return_cards(2, true)),
                ],
            )
            // "The creature you sacrificed": its toughness as it last
            // existed (608.2h), 0 if you sacrificed none.
            .die_modifier(Amount::Quantity {
                of: Objects::Matching(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .among(Objects::named("sacrificed"))
                        .with(mtg_engine_core::target::Predicate::LastControlledBy(
                            ControllerFilter::You,
                        )),
                ),
                what: Quantity::Toughness,
            }),
        ]),
    )
}
