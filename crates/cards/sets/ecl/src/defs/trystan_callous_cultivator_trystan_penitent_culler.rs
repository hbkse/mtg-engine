use crate::helpers::*;
use crate::ids::TRYSTAN_CALLOUS_CULTIVATOR_TRYSTAN_PENITENT_CULLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Trystan, Callous Cultivator: Deathtouch
// Whenever this creature enters or transforms into Trystan, Callous Cultivator, mill three cards. Then if there is an Elf card in your graveyard, you gain 2 life.
// At the beginning of your first main phase, you may pay {B}. If you do, transform Trystan.
// // Trystan, Penitent Culler: Deathtouch
// Whenever this creature transforms into Trystan, Penitent Culler, mill three cards, then you may exile an Elf card from your graveyard. If you do, each opponent loses 2 life.
// At the beginning of your first main phase, you may pay {G}. If you do, transform Trystan.
pub fn card() -> CardDefinition {
    let elf_card_in_your_graveyard = || ObjectFilter::card_in_graveyard().you_own().subtype("Elf");
    CardDefinition::creature(
        TRYSTAN_CALLOUS_CULTIVATOR_TRYSTAN_PENITENT_CULLER,
        "Trystan, Callous Cultivator",
        "{2}{G}",
        &["Elf", "Druid"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::transforms_into_this()]),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(elf_card_in_your_graveyard()),
                            what: Aggregate::Count,
                        },
                        n: 1,
                    },
                    Effect::gain_life(2),
                ),
            ]),
        )
        .with_text("Whenever this creature enters or transforms into Trystan, Callous Cultivator, mill three cards. Then if there is an Elf card in your graveyard, you gain 2 life."),
    )
    .with_ability(first_main_phase_transform(
        "{B}",
        "At the beginning of your first main phase, you may pay {B}. If you do, transform Trystan.",
    ))
    .with_back_face(
        CardDefinition::creature(
            TRYSTAN_CALLOUS_CULTIVATOR_TRYSTAN_PENITENT_CULLER,
            "Trystan, Penitent Culler",
            "",
            &["Elf", "Warlock"],
            3,
            4,
        )
        .legendary()
        .with_color_indicator(&[mtg_engine_core::mana::Color::Black])
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::transforms_into_this(),
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(3),
                    },
                    Effect::ChooseCards {
                        together: vec![],
                        chooser: PlayerRef::Controller,
                        from: CardSource::Graveyard,
                        filter: elf_card_in_your_graveyard(),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Exile,
                        rest: RestDestination::Stay,
                    }.named("taken"),
                    // "If you do": a card was exiled this way.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("taken"),
                            n: 1,
                        },
                        Effect::LoseLife {
                            player: PlayerRef::EachOpponent,
                            amount: Amount::Fixed(2),
                        },
                    ),
                ]),
            )
            .with_text("Whenever this creature transforms into Trystan, Penitent Culler, mill three cards, then you may exile an Elf card from your graveyard. If you do, each opponent loses 2 life."),
        )
        .with_ability(first_main_phase_transform(
            "{G}",
            "At the beginning of your first main phase, you may pay {G}. If you do, transform Trystan.",
        )),
    )
}
