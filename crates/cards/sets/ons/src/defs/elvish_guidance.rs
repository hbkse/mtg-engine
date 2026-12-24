use crate::helpers::*;
use crate::ids::ELVISH_GUIDANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Elvish Guidance: Enchant land
// Whenever enchanted land is tapped for mana, its controller adds an additional {G} for each Elf on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ELVISH_GUIDANCE,
        "Elvish Guidance",
        "{2}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(
        Ability::triggered(
            // Rule 605.1b: a triggered mana ability.
            Trigger::TappedForMana(ObjectFilter::attached()),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::ControllerOf(That::Triggering),
                effect: Box::new(Effect::produce(ManaProduce::Per {
                    mana: ManaType::Green,
                    filter: of_type("Elf"),
                })),
            },
        )
        .with_text("Whenever enchanted land is tapped for mana, its controller adds an additional {G} for each Elf on the battlefield."),
    )
}
