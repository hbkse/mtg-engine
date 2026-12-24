use crate::helpers::*;
use crate::ids::THE_RESTORATION_OF_EIGANJO_ARCHITECT_OF_RESTORATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// The Restoration of Eiganjo: (As this Saga enters and after your draw step, add a lore counter.)
// I — Search your library for a basic Plains card, reveal it, put it into your hand, then shuffle.
// II — You may discard a card. When you do, return target permanent card with mana value 2 or less from your graveyard to the battlefield tapped.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Architect of Restoration: Vigilance
// Whenever this creature attacks or blocks, create a 1/1 colorless Spirit creature token.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        THE_RESTORATION_OF_EIGANJO_ARCHITECT_OF_RESTORATION,
        "The Restoration of Eiganjo",
        "{2}{W}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::search_library(
                ObjectFilter::basic_land_card_in_library().subtype("Plains"),
                1,
                CardDestination::Hand,
            ),
        )
        .with_text("I — Search your library for a basic Plains card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(
                        permanent_card(FilterZone::Graveyard)
                            .you_control()
                            .max_mana_value(2),
                    )],
                    effect: Box::new(Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: true,
                        counters: vec![],
                    }),
                })),
                otherwise: None,
            },
        )
        .with_text("II — You may discard a card. When you do, return target permanent card with mana value 2 or less from your graveyard to the battlefield tapped."),
    )
    .with_ability(
        // Rule 712.11a: it returns with its back face up.
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::PutOntoBattlefieldTransformed(Objects::named("exiled")),
            ]),
        )
        .with_text("III — Exile this Saga, then return it to the battlefield transformed under your control."),
    )
    .with_back_face(
        CardDefinition::creature(
            THE_RESTORATION_OF_EIGANJO_ARCHITECT_OF_RESTORATION,
            "Architect of Restoration",
            "",
            &["Fox", "Monk"],
            3,
            4,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::White])
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_attacks(), Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: false,
                        blocked: None,
                    },
                ]),
                vec![],
                Effect::create_tokens(token("neo", token_ids::SPIRIT_1_1_COLORLESS), 1),
            )
            .with_text("Whenever this creature attacks or blocks, create a 1/1 colorless Spirit creature token."),
        ),
    )
}
