use crate::helpers::*;
use crate::ids::TIMOTHAR_BARON_OF_BATS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Timothar, Baron of Bats: Ward—Discard a card.
// Whenever another nontoken Vampire you control dies, you may pay {1} and exile it. If you do, create a 1/1 black Bat creature token with flying. It gains "When this token deals combat damage to a player, sacrifice it and return the exiled card to the battlefield tapped."
pub fn card() -> CardDefinition {
    let combat = Ability::triggered(
        Trigger::this_deals_combat_damage_to_player(),
        vec![],
        Effect::seq(vec![
            // Rule 607.2a: the card exiled as this token was created, named before
            // the token is gone.
            Effect::call("card", Objects::ExiledWithThis),
            Effect::sacrifice(Objects::This),
            Effect::PutOntoBattlefield {
                what: Objects::named("card"),
                owner_controls: false,
                tapped: true,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        ]),
    )
    .with_text("When this token deals combat damage to a player, sacrifice it and return the exiled card to the battlefield tapped.");
    CardDefinition::creature(
        TIMOTHAR_BARON_OF_BATS,
        "Timothar, Baron of Bats",
        "{4}{B}{B}",
        &["Vampire", "Noble"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::ward_with(
        ResolutionCost::Discard { count: 1 },
        "Discard a card.",
    ))
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::permanent()
                    .subtype("Vampire")
                    .token(false)
                    .you_control()
                    .other(),
            ),
            vec![],
            // The ruling: with the card gone, there's nothing to pay for.
            Effect::when(
                Condition::Matches {
                    what: Objects::Triggering,
                    filter: ObjectFilter::in_zone(FilterZone::Graveyard),
                },
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: mana_to_pay("{1}"),
                    then: Some(Box::new(Effect::seq(vec![
                        Effect::exile(Objects::Triggering).named("exiled"),
                        Effect::when(
                            Condition::Matches {
                                what: Objects::named("exiled"),
                                filter: ObjectFilter::in_zone(FilterZone::Exile),
                            },
                            Effect::seq(vec![
                                Effect::create_tokens(token("voc", token_ids::BAT_1_1_BLACK), 1)
                                    .named("created"),
                                // Rule 607.2a and the ruling: each token created is linked
                                // to the card.
                                Effect::ForEachObject {
                                    what: Objects::named("created"),
                                    effect: Box::new(Effect::exiled_with(
                                        Objects::named("exiled"),
                                        Objects::Affected,
                                    )),
                                },
                                // No duration (611.2a), and not copiable (707.2).
                                Effect::Continuous {
                                    what: Objects::named("created"),
                                    kind: ContinuousEffectKind::GainAbility(Box::new(combat)),
                                    until_end_of_turn: false,
                                },
                            ]),
                        ),
                    ]))),
                    otherwise: None,
                },
            ),
        )
        .with_text("Whenever another nontoken Vampire you control dies, you may pay {1} and exile it. If you do, create a 1/1 black Bat creature token with flying. It gains \"When this token deals combat damage to a player, sacrifice it and return the exiled card to the battlefield tapped.\""),
    )
}
