use crate::ids::TRANSPORTER_MALFUNCTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Transporter Malfunction: Transporter Malfunction deals 3 damage to any target.
// Beam me up {3}{R}{R}{R} (You may cast this card from your graveyard for {3}{R}{R}{R} if you also return a creature you control to its owner's hand. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRANSPORTER_MALFUNCTION, "Transporter Malfunction", "{1}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
        .with_ability(Ability::beam_me_up("{3}{R}{R}{R}"))
}
