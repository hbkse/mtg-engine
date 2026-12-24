use crate::ids::GOBLIN_PLATE_MAIL;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Goblin Plate Mail: When this Equipment enters, amass Goblins 1, then attach this Equipment to the amassed Army. (To amass Goblins 1, put a +1/+1 counter on an Army you control. It's also a Goblin. If you don't control an Army, create a 0/0 black Goblin Army creature token first.)
// Equipped creature gets +1/+0 and has menace.
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GOBLIN_PLATE_MAIL, "Goblin Plate Mail", "{1}{B/R}", "{4}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::amass_you("Goblin", 1).named("army"),
                // Rule 701.47c: the amassed Army is the chosen one.
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::named("army"),
                },
            ]))
            .with_text("When this Equipment enters, amass Goblins 1, then attach this Equipment to the amassed Army."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Menace))
}
