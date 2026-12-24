use crate::ids::DEMONIC_RUCKUS;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Menace, Trample},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Demonic Ruckus: Enchant creature
// Enchanted creature gets +1/+1 and has menace and trample.
// When this Aura is put into a graveyard from the battlefield, draw a card.
// Plot {R} (You may pay {R} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DEMONIC_RUCKUS,
        "Demonic Ruckus",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Menace))
    .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::attached_self(),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("When this Aura is put into a graveyard from the battlefield, draw a card."),
    )
    .with_ability(Ability::plot("{R}"))
}
