use crate::helpers::*;
use crate::ids::DOOM_CANNON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Doom Cannon: As this artifact enters, choose a creature type.
// {3}, {T}, Sacrifice a creature of the chosen type: This artifact deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DOOM_CANNON, "Doom Cannon", "{6}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{3}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(ObjectFilter::creature().chosen_type()),
                ],
                vec![TargetSpec::any_target()],
                Effect::damage(3, 0),
            )
            .with_text("{3}, {T}, Sacrifice a creature of the chosen type: This artifact deals 3 damage to any target."),
        )
}
