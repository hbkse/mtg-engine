use crate::helpers::*;
use crate::ids::GEMPALM_POLLUTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gempalm Polluter: Cycling {B}{B} ({B}{B}, Discard this card: Draw a card.)
// When you cycle this card, you may have target player lose life equal to the number of Zombies on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEMPALM_POLLUTER,
        "Gempalm Polluter",
        "{5}{B}",
        &["Zombie"],
        4,
        3,
    )
    .with_ability(Ability::cycling("{B}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::CycleThis,
            vec![TargetSpec::player()],
            may(Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: number_of("Zombie"),
            }),
        )
        .with_text("When you cycle this card, you may have target player lose life equal to the number of Zombies on the battlefield."),
    )
}
