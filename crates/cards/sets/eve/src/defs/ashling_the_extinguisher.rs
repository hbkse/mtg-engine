use crate::ids::ASHLING_THE_EXTINGUISHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ashling, the Extinguisher: Whenever Ashling deals combat damage to a player, choose target creature that player controls. The player sacrifices that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASHLING_THE_EXTINGUISHER,
        "Ashling, the Extinguisher",
        "{2}{B}{B}",
        &["Elemental", "Shaman"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![TargetSpec::object(
                ObjectFilter::creature().triggering_player_controls(),
            )],
            // Rule 701.21a: sacrificed by that player, if they still control
            // it. Ride-alongs after the target: the source, then the player.
            Effect::sacrifice_by(Objects::Target(0), PlayerRef::Triggering),
        )
        .with_text("Whenever Ashling deals combat damage to a player, choose target creature that player controls. The player sacrifices that creature."),
    )
}
