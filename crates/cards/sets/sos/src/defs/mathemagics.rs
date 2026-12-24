use crate::ids::MATHEMAGICS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Mathemagics: Target player draws 2ˣ cards. (2⁰ = 1, 2¹ = 2, 2² = 4, 2³ = 8, 2⁴ = 16, 2⁵ = 32, and so on.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MATHEMAGICS, "Mathemagics", "{X}{X}{U}{U}").spell(
        vec![TargetSpec::player()],
        Effect::DrawCards {
            player: PlayerRef::Target(0),
            count: Amount::TwoToThePowerOf(Box::new(Amount::X)),
        },
    )
}
