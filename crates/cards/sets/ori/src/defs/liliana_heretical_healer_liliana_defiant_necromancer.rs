use crate::helpers::*;
use crate::ids::LILIANA_HERETICAL_HEALER_LILIANA_DEFIANT_NECROMANCER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Liliana, Heretical Healer: Lifelink
// Whenever another nontoken creature you control dies, exile Liliana, Heretical Healer, then return her to the battlefield transformed under her owner's control. If you do, create a 2/2 black Zombie creature token.
// // Liliana, Defiant Necromancer: +2: Each player discards a card.
// −X: Return target nonlegendary creature card with mana value X from your graveyard to the battlefield.
// −8: You get an emblem with "Whenever a creature dies, return it to the battlefield under your control at the beginning of the next end step."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LILIANA_HERETICAL_HEALER_LILIANA_DEFIANT_NECROMANCER,
        "Liliana, Heretical Healer",
        "{1}{B}{B}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().you_control().other().token(false)),
            vec![],
            // Rule 712.11a: she returns transformed; "if you do" is her
            // having returned (400.7: the permanent, not a card she became).
            Effect::seq(vec![
                Effect::exile(Objects::Matching(ObjectFilter::attached_self())).named("exiled"),
                Effect::put_onto_battlefield_transformed(Objects::named("exiled"), PlayerRef::OwnerOfThis, None).named("entered"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("entered"),
                        n: 1,
                    },
                    Effect::create_tokens(token("ori", token_ids::ZOMBIE_2_2_BLACK), 1),
                ),
            ]),
        )
        .with_text("Whenever another nontoken creature you control dies, exile Liliana, Heretical Healer, then return her to the battlefield transformed under her owner's control. If you do, create a 2/2 black Zombie creature token."),
    )
    .with_back_face(
        CardDefinition::planeswalker(
            LILIANA_HERETICAL_HEALER_LILIANA_DEFIANT_NECROMANCER,
            "Liliana, Defiant Necromancer",
            "",
            "Liliana",
            3,
        )
        .legendary()
        // Rule 204: its color indicator.
        .with_color_indicator(&[Color::Black])
        .with_ability(
            Ability::loyalty(2, vec![], discard_for(1, PlayerRef::EachPlayer))
                .with_text("+2: Each player discards a card."),
        )
        .with_ability(
            // Rules 107.3a / 602.2b: the target's mana value is the X chosen
            // as it's activated.
            Ability::loyalty_minus_x(
                vec![TargetSpec::object(
                    creature_card_in_your_graveyard()
                        .not_supertype(Supertype::Legendary)
                        .mana_value_amount(Amount::X),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("−X: Return target nonlegendary creature card with mana value X from your graveyard to the battlefield."),
        )
        .with_ability(
            Ability::loyalty(
                -8,
                vec![],
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    // Rule 603.7c: the delayed trigger is about the card the
                    // creature became.
                    abilities: vec![Ability::triggered(
                        Trigger::dies(ObjectFilter::creature()),
                        vec![],
                        at_next_end_step(Effect::PutOntoBattlefield {
                            what: Objects::Triggering,
                            owner_controls: false,
                            under: Some(PlayerRef::Controller),
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        }),
                    )
                    .with_text("Whenever a creature dies, return it to the battlefield under your control at the beginning of the next end step.")],
                },
            )
            .with_text("−8: You get an emblem with \"Whenever a creature dies, return it to the battlefield under your control at the beginning of the next end step.\""),
        ),
    )
}
