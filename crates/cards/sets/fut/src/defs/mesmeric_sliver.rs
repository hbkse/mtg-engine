use crate::ids::MESMERIC_SLIVER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Mesmeric Sliver: All Slivers have "When this permanent enters, you may fateseal 1." (To fateseal 1, its controller looks at the top card of an opponent's library, then they may put that card on the bottom of that library.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MESMERIC_SLIVER,
        "Mesmeric Sliver",
        "{3}{U}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Sliver"),
        ability: Box::new(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::fateseal(1)),
                },
            )
            .with_text("When this permanent enters, you may fateseal 1."),
        ),
    }))
}
