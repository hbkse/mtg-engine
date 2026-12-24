use crate::helpers::*;
use crate::ids::CORSAIRS_OF_UMBAR;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Corsairs of Umbar: {2}{U}: Target Goblin, Orc, or Pirate can't be blocked this turn.
// Whenever this creature deals combat damage to a player, amass Orcs 3. (Put three +1/+1 counters on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORSAIRS_OF_UMBAR,
        "Corsairs of Umbar",
        "{3}{U}",
        &["Human", "Pirate"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![TargetSpec::object(ObjectFilter::permanent().with(
                Predicate::Subtype(strings(&["Goblin", "Orc", "Pirate"])),
            ))],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{2}{U}: Target Goblin, Orc, or Pirate can't be blocked this turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::amass_you("Orc", 3),
        )
        .with_text("Whenever this creature deals combat damage to a player, amass Orcs 3."),
    )
}
