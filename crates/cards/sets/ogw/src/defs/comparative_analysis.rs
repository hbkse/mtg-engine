use crate::ids::COMPARATIVE_ANALYSIS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Comparative Analysis: Surge {2}{U} (You may cast this spell for its surge cost if you or a teammate has cast another spell this turn.)
// Target player draws two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COMPARATIVE_ANALYSIS, "Comparative Analysis", "{3}{U}")
        .with_ability(Ability::surge("{2}{U}"))
        .spell(
            vec![TargetSpec::player()],
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        )
}
