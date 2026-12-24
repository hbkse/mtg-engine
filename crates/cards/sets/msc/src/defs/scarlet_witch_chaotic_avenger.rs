use crate::helpers::*;
use crate::ids::SCARLET_WITCH_CHAOTIC_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Scarlet Witch, Chaotic Avenger: Flying
// Whenever Scarlet Witch deals combat damage to a player, look at the top two cards of your library, then exile them face down. Then you may cast a Hero or noncreature spell from among cards exiled with Scarlet Witch without paying its mana cost.
pub fn card() -> CardDefinition {
    let top_two = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(2)),
    };
    CardDefinition::creature(
        SCARLET_WITCH_CHAOTIC_AVENGER,
        "Scarlet Witch, Chaotic Avenger",
        "{2}{U}{R}",
        &["Mutant", "Warlock", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                // Rule 406.3: having looked at them, you may keep looking at
                // them in exile, and so cast one of them (406.3b).
                Effect::LookAt {
                    what: top_two(),
                    player: PlayerRef::Controller,
                },
                Effect::ExileFaceDownWithSource(top_two()),
                Effect::cast_any_number(
                    Objects::Matching(ObjectFilter::card_in_exile().exiled_with_source()),
                    true,
                )
                .cast_up_to(1)
                .casting_spells(ObjectFilter::spell().any_of(vec![
                    ObjectFilter::spell().subtype("Hero"),
                    noncreature_spell(),
                ])),
            ]),
        )
        .with_text("Whenever Scarlet Witch deals combat damage to a player, look at the top two cards of your library, then exile them face down. Then you may cast a Hero or noncreature spell from among cards exiled with Scarlet Witch without paying its mana cost."),
    )
}
