use crate::helpers::*;
use crate::ids::NEW_HORIZONS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// New Horizons: Enchant land. When this Aura enters, put a +1/+1 counter on target creature you control. Enchanted land has "{T}: Add two mana of any one color."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        NEW_HORIZONS,
        "New Horizons",
        "{2}{G}",
        ObjectFilter::permanent().with_type(Land),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control()],
            plus_counter(0),
        )
        .with_text("When this Aura enters, put a +1/+1 counter on target creature you control."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 2,
            }),
        )),
    }))
}
