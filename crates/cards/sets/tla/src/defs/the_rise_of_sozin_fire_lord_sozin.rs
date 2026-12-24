use crate::helpers::*;
use crate::ids::THE_RISE_OF_SOZIN_FIRE_LORD_SOZIN;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, ResolutionCost,
    RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec, Together};

// The Rise of Sozin: (As this Saga enters and after your draw step, add a lore counter.)
// I — Destroy all creatures.
// II — Choose a card name. Search target opponent's graveyard, hand, and library for up to four cards with that name and exile them. Then that player shuffles.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Fire Lord Sozin: Menace, firebending 3 (Whenever this creature attacks, add {R}{R}{R}. This mana lasts until end of combat.)
// Whenever Fire Lord Sozin deals combat damage to a player, you may pay {X}. When you do, put any number of target creature cards with total mana value X or less from that player's graveyard onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_RISE_OF_SOZIN_FIRE_LORD_SOZIN, "The Rise of Sozin", "{4}{B}{B}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            )
            .with_text("I — Destroy all creatures."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::ChooseCardName(EnterChoiceKind::CardName),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Several(vec![
                            CardSource::GraveyardOf(PlayerRef::Target(0)),
                            CardSource::HandOf(PlayerRef::Target(0)),
                            CardSource::LibraryOf(PlayerRef::Target(0)),
                        ]),
                        filter: ObjectFilter::in_zone(FilterZone::Any).chosen_name(),
                        min: 0,
                        max: 4,
                        destination: CardDestination::Exile,
                        rest: RestDestination::ShuffleLibrary,
                        together: vec![],
                    },
                ]),
            )
            .with_text("II — Choose a card name. Search target opponent's graveyard, hand, and library for up to four cards with that name and exile them. Then that player shuffles."),
        )
        .with_ability(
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
                THE_RISE_OF_SOZIN_FIRE_LORD_SOZIN,
                "Fire Lord Sozin",
                "",
                &["Human", "Noble"],
                5,
                5,
            )
            .legendary()
            .with_color_indicator(&[mtg_engine_core::mana::Color::Black])
            .with_keywords(&[Keyword::Menace])
            .with_ability(Ability::firebending(3))
            .with_ability(
                Ability::triggered(
                    Trigger::this_deals_combat_damage_to_player(),
                    vec![],
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Mana {
                            mana: cost("{X}"),
                            life: 0,
                        },
                        // Rules 603.12 / 603.3d: "that player" is the one
                        // the parent ability triggered on.
                        then: Some(Box::new(Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::object(
                                ObjectFilter::card_in_graveyard()
                                    .with_type(CardType::Creature)
                                    .triggering_player_controls(),
                            )
                            .any_number()
                            .together(Together::TotalManaValueAtMost(Amount::X))],
                            effect: Box::new(Effect::PutOntoBattlefield {
                                what: Objects::EachTarget,
                                owner_controls: false,
                                tapped: false,
                                counters: vec![],
                                under: None,
                                attached_to: None,
                            }),
                        })),
                        otherwise: None,
                    },
                )
                .with_text("Whenever Fire Lord Sozin deals combat damage to a player, you may pay {X}. When you do, put any number of target creature cards with total mana value X or less from that player's graveyard onto the battlefield under your control."),
            ),
        )
}
