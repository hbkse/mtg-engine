use crate::helpers::*;
use crate::ids::MOX_OPAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mox Opal: Metalcraft — {T}: Add one mana of any color. Activate only if you control three or more artifacts.
pub fn card() -> CardDefinition {
    let mana_ability = Ability::Activated(ActivatedAbility {
        mana_ability: true,
        condition: Some(metalcraft()),
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        )
    });
    CardDefinition::artifact(MOX_OPAL, "Mox Opal", "{0}")
        .legendary()
        .with_ability(mana_ability)
}
