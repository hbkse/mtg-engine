use crate::helpers::*;
use crate::ids::STRENGTH_BOBBLEHEAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Strength Bobblehead: {T}: Add one mana of any color.
// {3}, {T}: Put X +1/+1 counters on target creature, where X is the number of Bobbleheads you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let bobbleheads = count(
        ObjectFilter::permanent()
            .subtype("Bobblehead")
            .you_control(),
    );
    CardDefinition::artifact(STRENGTH_BOBBLEHEAD, "Strength Bobblehead", "{3}").with_subtypes(&["Bobblehead"]).with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
.with_ability(
    Ability::activated_sorcery(
        vec![mana("{3}"), Cost::Tap],
        vec![TargetSpec::creature()],
        Effect::PutCounters { on: Objects::Target(0), counter: CounterKind::PlusOnePlusOne, count: bobbleheads },
    )
    .with_text("{3}, {T}: Put X +1/+1 counters on target creature, where X is the number of Bobbleheads you control. Activate only as a sorcery."),
)
}
