use crate::helpers::*;
use crate::ids::HUNTED_TROLL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Hunted Troll: When this creature enters, target opponent creates four 1/1 blue Faerie creature tokens with flying.
// {G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUNTED_TROLL,
        "Hunted Troll",
        "{2}{G}{G}",
        &["Troll", "Warrior"],
        8,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::create_tokens_for(
                PlayerRef::Target(0),
                token("rav", token_ids::FAERIE_1_1_BLUE_FLYING),
                Amount::Fixed(4),
            ),
        )
        .with_text("When this creature enters, target opponent creates four 1/1 blue Faerie creature tokens with flying."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{G}: Regenerate this creature."),
    )
}
