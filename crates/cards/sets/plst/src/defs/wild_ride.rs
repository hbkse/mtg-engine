use crate::ids::WILD_RIDE;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Wild Ride: Target creature gets +3/+0 and gains haste until end of turn.
// Harmonize {4}{R} (You may cast this card from your graveyard for its harmonize cost. You may tap a creature you control to reduce that cost by {X}, where X is its power. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WILD_RIDE, "Wild Ride", "{R}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 3, 0),
                Effect::gain_keyword(Objects::Target(0), Haste),
            ]),
        )
        .with_ability(Ability::harmonize("{4}{R}"))
}
