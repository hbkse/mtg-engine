use crate::helpers::*;
use crate::ids::SPACE_BELEREN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Space Beleren: Space sculptor (Space Beleren divides the battlefield into alpha, beta, and gamma sectors. If a creature isn't assigned to a sector, its controller assigns it to one. Opponents assign first.)
// +1: Creatures in each sector can be blocked this turn only by creatures in the same sector.
// −1: Put a +1/+1 counter on each creature in the sector of your choice.
// −5: Destroy all creatures in the sector of your choice.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(SPACE_BELEREN, "Space Beleren", "{2}{W}{U}", "Jace", 3)
        .legendary()
        .with_ability(Ability::space_sculptor())
        .with_ability(
            Ability::loyalty(1, vec![], Effect::blocked_only_in_the_same_sector())
                .with_text("+1: Creatures in each sector can be blocked this turn only by creatures in the same sector."),
        )
        .with_ability(
            Ability::loyalty(
                -1,
                vec![],
                Effect::in_sector_of_your_choice(|there| {
                    plus_one_counter_on(Objects::Matching(there))
                }),
            )
            .with_text("−1: Put a +1/+1 counter on each creature in the sector of your choice."),
        )
        .with_ability(
            Ability::loyalty(
                -5,
                vec![],
                Effect::in_sector_of_your_choice(|there| {
                    Effect::Destroy(Objects::Matching(there))
                }),
            )
            .with_text("−5: Destroy all creatures in the sector of your choice."),
        )
}
