use crate::helpers::*;
use crate::ids::WANTED_SCOUNDRELS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wanted Scoundrels: When this creature dies, target opponent creates two Treasure tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WANTED_SCOUNDRELS,
        "Wanted Scoundrels",
        "{1}{B}",
        &["Human", "Pirate"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::opponent()],
            Effect::create_tokens_for(
                PlayerRef::Target(0),
                token("xln", token_ids::TREASURE),
                Amount::Fixed(2),
            ),
        )
        .with_text("When this creature dies, target opponent creates two Treasure tokens."),
    )
}
