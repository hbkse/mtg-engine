use crate::helpers::*;
use crate::ids::GIANTS_BOULDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::target::TargetSpec;

// Giant's Boulder: When this artifact enters, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
// {1}, {T}: Add one mana of any color.
// {7}, {T}, Sacrifice this artifact: Destroy target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GIANTS_BOULDER, "Giant's Boulder", "{1}")
        .with_ability(
            Ability::when_enters(Effect::scry(2)).with_text("When this artifact enters, scry 2."),
        )
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{7}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::permanent()],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{7}, {T}, Sacrifice this artifact: Destroy target permanent."),
        )
}
