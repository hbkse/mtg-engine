use crate::helpers::*;
use crate::ids::KESTIA_THE_CULTIVATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kestia, the Cultivator: Bestow {3}{G}{W}{U} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Enchanted creature gets +4/+4.
// Whenever an enchanted creature or enchantment creature you control attacks, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KESTIA_THE_CULTIVATOR, "Kestia, the Cultivator", "{1}{G}{W}{U}", &["Nymph"], 4, 4)
        .also_type(CardType::Enchantment)
        .legendary()
        .bestow("{3}{G}{W}{U}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 4))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(enchanted_or_enchantment_creature().you_control()),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever an enchanted creature or enchantment creature you control attacks, draw a card."),
        )
}
