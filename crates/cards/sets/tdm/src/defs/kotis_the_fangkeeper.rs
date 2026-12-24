use crate::ids::KOTIS_THE_FANGKEEPER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Kotis, the Fangkeeper: Indestructible
// Whenever Kotis deals combat damage to a player, exile the top X cards of their library, where X is the amount of damage dealt. You may cast any number of spells with mana value X or less from among them without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOTIS_THE_FANGKEEPER,
        "Kotis, the Fangkeeper",
        "{1}{B}{G}{U}",
        &["Zombie", "Warrior"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Triggering,
                    count: Box::new(Amount::EventAmount),
                }).named("exiled"),
                Effect::CastAnyNumber {
                    what: Objects::Matching(ObjectFilter::card_in_exile().among(Objects::named("exiled"))),
                    free: true,
                    play_lands: false,
                    // "Spells with mana value X or less": each spell as cast
                    // (601.3, 716.3), not the card.
                    spells: Some(ObjectFilter::spell().max_mana_value_amount(Amount::EventAmount)),
                    max_total_mana_value: None,
                    exiled_instead_of_graveyard: false,
                    max: None,
                },
            ]),
        )
        .with_text("Whenever Kotis deals combat damage to a player, exile the top X cards of their library, where X is the amount of damage dealt. You may cast any number of spells with mana value X or less from among them without paying their mana costs."),
    )
}
