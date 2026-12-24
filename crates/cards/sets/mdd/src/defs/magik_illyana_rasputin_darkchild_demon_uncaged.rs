use crate::helpers::*;
use crate::ids::MAGIK_ILLYANA_RASPUTIN_DARKCHILD_DEMON_UNCAGED;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ExileUntil;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayTerms;
use mtg_engine_core::effect::PlayUntil;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::Window;
use mtg_engine_core::target::ObjectFilter;

// Magik, Illyana Rasputin: At the beginning of your upkeep, exile the top card of your library. You may play that card this turn.
// At the beginning of your end step, if you've sacrificed two or more permanents this turn, you may transform Magik.
// // Darkchild, Demon Uncaged: At the beginning of your upkeep, exile cards from the top of your library until you exile a nonland card. You may play those cards this turn.
// Pay 4 life: Darkchild gains indestructible until end of turn. Tap her.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAGIK_ILLYANA_RASPUTIN_DARKCHILD_DEMON_UNCAGED, "Magik, Illyana Rasputin", "{1}{B}{R}", &["Mutant", "Sorcerer", "Hero"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                may_play_top(1, None, PlayUntil::EndOfTurn),
            )
            .with_text("At the beginning of your upkeep, exile the top card of your library. You may play that card this turn."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::AmountAtLeast {
                    amount: Amount::CountEvents {
                        event: EventFilter::new(EventKind::Sacrificed).by(Who::You),
                        window: Window::ThisTurn,
                    },
                    n: 2,
                },
                vec![],
                // Rule 712.3: a modal double-faced card's ability may
                // transform it.
                Effect::Optional {
                    effect: Box::new(Effect::Transform(Objects::This)),
                },
            )
            .with_text("At the beginning of your end step, if you've sacrificed two or more permanents this turn, you may transform Magik."),
        )
        .with_modal_back_face(
            CardDefinition::creature(MAGIK_ILLYANA_RASPUTIN_DARKCHILD_DEMON_UNCAGED, "Darkchild, Demon Uncaged", "{3}{B}{R}", &["Mutant", "Demon", "Sorcerer"], 4, 4)
                .legendary()
                .with_ability(
                    Ability::triggered(
                        Trigger::your_upkeep(),
                        vec![],
                        Effect::seq(vec![
                            Effect::ExileFromTopUntil {
                                player: PlayerRef::Controller,
                                until: ExileUntil::Matching(
                                    ObjectFilter::card_in_exile().not_type(CardType::Land),
                                ),
                                with_source: false,
                            }
                            .named("exiled"),
                            Effect::MayPlay {
                                what: Objects::named("exiled"),
                                choose: None,
                                until: PlayUntil::EndOfTurn,
                                free: false,
                                cast_only: false,
                                terms: PlayTerms::default(),
                            },
                        ]),
                    )
                    .with_text("At the beginning of your upkeep, exile cards from the top of your library until you exile a nonland card. You may play those cards this turn."),
                )
                .with_ability(
                    Ability::activated(
                        vec![Cost::PayLife(4)],
                        vec![],
                        Effect::seq(vec![
                            Effect::gain_keyword(Objects::This, Keyword::Indestructible),
                            Effect::Tap(Objects::This),
                        ]),
                    )
                    .with_text("Pay 4 life: Darkchild gains indestructible until end of turn. Tap her."),
                ),
        )
}
