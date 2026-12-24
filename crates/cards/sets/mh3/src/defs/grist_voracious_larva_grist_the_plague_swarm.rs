use crate::helpers::*;
use crate::ids::GRIST_VORACIOUS_LARVA_GRIST_THE_PLAGUE_SWARM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Grist, Voracious Larva: Deathtouch
// Whenever Grist or another creature you control enters, if it entered from your graveyard or you cast it from your graveyard, you may pay {G}. If you do, exile Grist, then return it to the battlefield transformed under its owner's control.
// // Grist, the Plague Swarm: +1: Create a 1/1 black and green Insect creature token, then mill two cards. Put a deathtouch counter on the token if a black card was milled this way.
// −2: Destroy target artifact or enchantment.
// −6: For each creature card in your graveyard, create a token that's a copy of it, except it's a 1/1 black and green Insect.
pub fn card() -> CardDefinition {
    // "Grist or another creature you control"; "your graveyard": a card
    // enters or is cast from its owner's (rule 404.2), so it's yours.
    let yours = || {
        ObjectFilter::permanent().you_own().any_of(vec![
            ObjectFilter::attached_self(),
            creatures_you_control().other(),
        ])
    };
    let entered_from_your_graveyard =
        Trigger::On(EventFilter::enters(yours()).from(FilterZone::Graveyard));
    // Rule 601.2a: and you cast it.
    let cast_from_your_graveyard = Trigger::enters(
        yours()
            .cast_from(FilterZone::Graveyard)
            .cast_by(ControllerFilter::You),
    );
    CardDefinition::creature(
        GRIST_VORACIOUS_LARVA_GRIST_THE_PLAGUE_SWARM,
        "Grist, Voracious Larva",
        "{G}",
        &["Insect"],
        1,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![entered_from_your_graveyard, cast_from_your_graveyard]),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{G}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    // Rule 400.7: only the permanent, not the card it became.
                    Effect::exile(Objects::Matching(ObjectFilter::attached_self()))
                        .named("exiled"),
                    Effect::put_onto_battlefield_transformed(
                        Objects::named("exiled"),
                        PlayerRef::OwnerOfThis,
                        None,
                    ),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever Grist or another creature you control enters, if it entered from your graveyard or you cast it from your graveyard, you may pay {G}. If you do, exile Grist, then return it to the battlefield transformed under its owner's control."),
    )
    .with_back_face(
        CardDefinition::planeswalker(
            GRIST_VORACIOUS_LARVA_GRIST_THE_PLAGUE_SWARM,
            "Grist, the Plague Swarm",
            "",
            "Grist",
            3,
        )
        .legendary()
        .with_color_indicator(&[Color::Black, Color::Green])
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("mh3", token_ids::INSECT_1_1_BLACK_GREEN), 1)
                        .named("created"),
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(2),
                    }
                    .named("milled"),
                    // Rule 701.17c: whichever zone the milled cards are in.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: count(
                                ObjectFilter::in_zone(FilterZone::Any)
                                    .color(Color::Black)
                                    .among(Objects::named("milled")),
                            ),
                            n: 1,
                        },
                        put_counters(Objects::named("created"), named("deathtouch"), 1),
                    ),
                ]),
            )
            .with_text("+1: Create a 1/1 black and green Insect creature token, then mill two cards. Put a deathtouch counter on the token if a black card was milled this way."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![TargetSpec::object(artifact_or_enchantment())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("−2: Destroy target artifact or enchantment."),
        )
        .with_ability(
            Ability::loyalty(
                -6,
                vec![],
                // Rule 707.9b: not "in addition": Insect replaces the
                // creature types, black and green the colors.
                token_copy(
                    Objects::Matching(creature_card_in_your_graveyard()),
                    CopyExceptions {
                        power_toughness: Some((1, 1)),
                        set_colors: Some(vec![Color::Black, Color::Green]),
                        set_subtypes: Some(strings(&["Insect"])),
                        ..Default::default()
                    },
                ),
            )
            .with_text("−6: For each creature card in your graveyard, create a token that's a copy of it, except it's a 1/1 black and green Insect."),
        ),
    )
}
