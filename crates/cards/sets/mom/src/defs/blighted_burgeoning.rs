use crate::helpers::*;
use crate::ids::BLIGHTED_BURGEONING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Blighted Burgeoning: Enchant land
// When this Aura enters, incubate 2. (Create an Incubator token with two +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
// Whenever enchanted land is tapped for mana, its controller adds an additional one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BLIGHTED_BURGEONING,
        "Blighted Burgeoning",
        "{2}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(
        Ability::when_enters(Effect::incubate(Amount::Fixed(2)))
            .with_text("When this Aura enters, incubate 2."),
    )
    .with_ability(additional_mana_of_any_color())
}
