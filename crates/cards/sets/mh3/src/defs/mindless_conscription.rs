use crate::ids::MINDLESS_CONSCRIPTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mindless Conscription: When this enchantment enters and whenever you draw your third card each turn, amass Zombies 3. (Put three +1/+1 counters on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MINDLESS_CONSCRIPTION, "Mindless Conscription", "{2}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_enters(),
                    Trigger::draws(Who::You, Some(3)),
                ]),
                vec![],
                Effect::amass_you("Zombie", 3),
            )
            .with_text("When this enchantment enters and whenever you draw your third card each turn, amass Zombies 3."),
        )
}
