use crate::ids::DEFILER_OF_SOULS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Defiler of Souls: Flying
// At the beginning of each player's upkeep, that player sacrifices a monocolored creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEFILER_OF_SOULS, "Defiler of Souls", "{3}{B}{B}{R}", &["Demon"], 5, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::ActivePlayer,
                    filter: ObjectFilter::creature().monocolored(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of each player's upkeep, that player sacrifices a monocolored creature of their choice."),
        )
}
