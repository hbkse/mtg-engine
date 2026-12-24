use crate::helpers::*;
use crate::ids::FIND_THE_PATH;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Find the Path: Enchant land
// When this Aura enters, venture into the dungeon. (Enter the first room or advance to the next room.)
// Enchanted land has "{T}: Add {G}{G}."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FIND_THE_PATH,
        "Find the Path",
        "{2}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(
        Ability::when_enters(Effect::venture())
            .with_text("When this Aura enters, venture into the dungeon."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green, ManaType::Green])),
        )),
    }))
}
