use crate::ids::BAZAAR_TRADER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bazaar Trader: {T}: Target player gains control of target artifact, creature, or land you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BAZAAR_TRADER, "Bazaar Trader", "{1}{R}", &["Goblin"], 1, 1)
        .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![
                TargetSpec::player(),
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Artifact, CardType::Creature, CardType::Land])
                        .you_control(),
                ),
            ],
            Effect::GainControl {
                what: Objects::Target(1),
                player: PlayerRef::Target(0),
                until_end_of_turn: false,
            },
        )
        .with_text(
            "{T}: Target player gains control of target artifact, creature, or land you control.",
        ),
    )
}
