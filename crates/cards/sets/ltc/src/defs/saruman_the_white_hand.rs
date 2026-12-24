use crate::helpers::*;
use crate::ids::SARUMAN_THE_WHITE_HAND;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Saruman, the White Hand: Whenever you cast a noncreature spell, amass Orcs X, where X is that spell's mana value. (Put X +1/+1 counters on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
// Goblins and Orcs you control have ward {2}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SARUMAN_THE_WHITE_HAND, "Saruman, the White Hand", "{1}{U}{B}{R}", &["Avatar", "Wizard"], 2, 5)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, noncreature_spell()),
                vec![],
                Effect::amass(PlayerRef::Controller, "Orc", that_spells_mana_value()),
            )
            .with_text("Whenever you cast a noncreature spell, amass Orcs X, where X is that spell's mana value."),
        )
        // One filter for both types: a Goblin Orc gets one instance.
        .with_ability(have(
            ObjectFilter::permanent()
                .you_control()
                .with(Predicate::Subtype(strings(&["Goblin", "Orc"]))),
            Ability::ward("{2}", 0),
        ))
}
