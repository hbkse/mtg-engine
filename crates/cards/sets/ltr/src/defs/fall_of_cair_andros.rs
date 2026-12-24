use crate::helpers::*;
use crate::ids::FALL_OF_CAIR_ANDROS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::TargetSpec;

// Fall of Cair Andros: Whenever a creature an opponent controls is dealt excess noncombat damage, amass Orcs X, where X is that excess damage. (Put X +1/+1 counters on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
// {7}{R}: This enchantment deals 7 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FALL_OF_CAIR_ANDROS, "Fall of Cair Andros", "{2}{R}")
    .with_ability(
        // Rules 120.10 / 603.2: the excess of that damage event.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::RecipientDealtDamage)
                    .object(opponents_creature())
                    .with(EventPredicate::Combat(false))
                    .with(EventPredicate::Excess),
            ),
            vec![],
            Effect::amass(PlayerRef::Controller, "Orc", Amount::EventExcessDamage),
        )
        .with_text("Whenever a creature an opponent controls is dealt excess noncombat damage, amass Orcs X, where X is that excess damage."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{7}{R}")],
            vec![TargetSpec::creature()],
            Effect::damage(7, 0),
        )
        .with_text("{7}{R}: This enchantment deals 7 damage to target creature."),
    )
}
