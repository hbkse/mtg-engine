use crate::helpers::*;
use crate::ids::ODUNOS_RIVER_TRAWLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Odunos River Trawler: When this creature enters, return target enchantment creature card from your graveyard to your hand.
// {W}, Sacrifice this creature: Return target enchantment creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let target = || {
        vec![TargetSpec::object(
            creature_card_in_your_graveyard().with(Predicate::Type(vec![CardType::Enchantment])),
        )]
    };
    CardDefinition::creature(
        ODUNOS_RIVER_TRAWLER,
        "Odunos River Trawler",
        "{2}{B}",
        &["Zombie"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            target(),
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target enchantment creature card from your graveyard to your hand."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::SacrificeThis],
            target(),
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{W}, Sacrifice this creature: Return target enchantment creature card from your graveyard to your hand."),
    )
}
