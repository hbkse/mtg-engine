use crate::helpers::*;
use crate::ids::THE_DRAGON_KAMI_REBORN_DRAGON_KAMIS_EGG;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// The Dragon-Kami Reborn: (As this Saga enters and after your draw step, add a lore counter.)
// I, II — You gain 2 life. Look at the top three cards of your library. Exile one of them face down with a hatching counter on it, then put the rest on the bottom of your library in any order.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Dragon-Kami's Egg: Whenever this creature or a Dragon you control dies, you may cast a creature spell from among cards you own in exile with hatching counters on them without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        THE_DRAGON_KAMI_REBORN_DRAGON_KAMIS_EGG,
        "The Dragon-Kami Reborn",
        "{2}{G}",
    )
    .with_ability(
        Ability::chapter(
            &[1, 2],
            vec![],
            Effect::seq(vec![
                Effect::gain_life(2),
                // Rule 406.3: exiled face down; the counter goes on that card.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(3),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::ExileFaceDown,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                }.named("taken"),
                put_counters(Objects::named("taken"), named("hatching"), 1),
            ]),
        )
        .with_text("I, II — You gain 2 life. Look at the top three cards of your library. Exile one of them face down with a hatching counter on it, then put the rest on the bottom of your library in any order."),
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
            THE_DRAGON_KAMI_REBORN_DRAGON_KAMIS_EGG,
            "Dragon-Kami's Egg",
            "",
            &["Egg"],
            0,
            1,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::Green])
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::permanent().subtype("Dragon").you_control(),
                ])),
                vec![],
                // Rules 608.2g / 601.2b-c: one of them cast while this
                // resolves, judged as the spell proposed (a face-down card
                // has its own characteristics once cast, 406.3a; a modal
                // double-faced card by the face cast, 712.9; an adventurer
                // card not as its Adventure, 716.3).
                Effect::cast_any_number(
                    Objects::Matching(
                        ObjectFilter::card_in_exile()
                            .you_own()
                            .with_counter(named("hatching")),
                    ),
                    true,
                )
                .cast_up_to(1)
                .casting_spells(ObjectFilter::spell().with_type(CardType::Creature)),
            )
            .with_text("Whenever this creature or a Dragon you control dies, you may cast a creature spell from among cards you own in exile with hatching counters on them without paying its mana cost."),
        ),
    )
}
