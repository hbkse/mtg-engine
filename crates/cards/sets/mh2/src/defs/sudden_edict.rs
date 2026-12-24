use crate::ids::SUDDEN_EDICT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sudden Edict: Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// Target player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUDDEN_EDICT, "Sudden Edict", "{1}{B}")
        .with_keywords(&[Keyword::SplitSecond])
        .spell(
            vec![TargetSpec::player()],
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
}
