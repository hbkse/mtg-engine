use crate::helpers::*;
use crate::ids::NIGHTSHADE_HARVESTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nightshade Harvester: Whenever a land an opponent controls enters, that player loses 1 life. Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTSHADE_HARVESTER,
        "Nightshade Harvester",
        "{3}{B}",
        &["Elf", "Shaman"],
        2,
        2,
    )
    .with_ability(
        // "That player" is its controller.
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .opponent_controls(),
            ),
            vec![],
            Effect::seq(vec![
                lose(1, PlayerRef::ControllerOf(That::Triggering)),
                plus_one_counter(Objects::This),
            ]),
        )
        .with_text("Whenever a land an opponent controls enters, that player loses 1 life. Put a +1/+1 counter on this creature."),
    )
}
