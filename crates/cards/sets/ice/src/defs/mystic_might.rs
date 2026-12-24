use crate::ids::MYSTIC_MIGHT;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mystic Might: Enchant land you control
// Cumulative upkeep {1}{U} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// Enchanted land has "{T}: Target creature gets +2/+2 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MYSTIC_MIGHT,
        "Mystic Might",
        "{U}",
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control(),
    )
    .with_ability(Ability::cumulative_upkeep("{1}{U}"))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::pump(Objects::Target(0), 2, 2),
            )
            .with_text("{T}: Target creature gets +2/+2 until end of turn."),
        ),
    }))
}
