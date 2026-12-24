use crate::ids::HOSTILE_REALM;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Hostile Realm: Enchant land
// Enchanted land has "{T}: Target creature can't block this turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        HOSTILE_REALM,
        "Hostile Realm",
        "{2}{R}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::CantBlock),
            )
            .with_text("{T}: Target creature can't block this turn."),
        ),
    }))
}
