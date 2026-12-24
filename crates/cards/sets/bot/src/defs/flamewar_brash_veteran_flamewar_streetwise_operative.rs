use crate::helpers::*;
use crate::ids::FLAMEWAR_BRASH_VETERAN_FLAMEWAR_STREETWISE_OPERATIVE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Flamewar, Brash Veteran: More Than Meets the Eye {B}{R} (You may cast this card converted for {B}{R}.)
// Sacrifice another artifact: Put a +1/+1 counter on Flamewar and convert it. Activate only as a sorcery.
// {1}, Discard your hand: Put all exiled cards you own with intel counters on them into your hand.
// Flamewar, Streetwise Operative: Living metal (During your turn, this Vehicle is also a creature.)
// Menace, deathtouch
// Whenever Flamewar deals combat damage to a player, exile that many cards from the top of your library face down. Put an intel counter on each of them. Convert Flamewar.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMEWAR_BRASH_VETERAN_FLAMEWAR_STREETWISE_OPERATIVE,
        "Flamewar, Brash Veteran",
        "{1}{B}{R}",
        &["Robot"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(Ability::more_than_meets_the_eye("{B}{R}"))
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control()
                    .other(),
            )],
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                Effect::Convert(Objects::This),
            ]),
        )
        .with_text("Sacrifice another artifact: Put a +1/+1 counter on Flamewar and convert it. Activate only as a sorcery."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::DiscardHand],
            vec![],
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::card_in_exile()
                    .you_own()
                    .with_counter(named("intel")),
            )),
        )
        .with_text("{1}, Discard your hand: Put all exiled cards you own with intel counters on them into your hand."),
    )
    .with_back_face(
        CardDefinition::artifact(
            FLAMEWAR_BRASH_VETERAN_FLAMEWAR_STREETWISE_OPERATIVE,
            "Flamewar, Streetwise Operative",
            "",
        )
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(2, 1)
        .with_color_indicator(&[Color::Black, Color::Red])
        .with_ability(Ability::living_metal())
        .with_keywords(&[Keyword::Menace, Keyword::Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    Effect::ExileFaceDown(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::EventAmount),
                    })
                    .named("exiled"),
                    put_counters(Objects::named("exiled"), named("intel"), 1),
                    Effect::Convert(Objects::This),
                ]),
            )
            .with_text("Whenever Flamewar deals combat damage to a player, exile that many cards from the top of your library face down. Put an intel counter on each of them. Convert Flamewar."),
        ),
    )
}
