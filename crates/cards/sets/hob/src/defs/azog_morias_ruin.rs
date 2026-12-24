use crate::ids::AZOG_MORIAS_RUIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Azog, Moria's Ruin: When Azog enters, destroy up to one other target creature. Its controller amasses Goblins X, where X is that creature's power. If you controlled that creature, draw a card. (To amass Goblins X, that player puts X +1/+1 counters on an Army they control. It's also a Goblin. If they don't control an Army, they create a 0/0 black Goblin Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZOG_MORIAS_RUIN,
        "Azog, Moria's Ruin",
        "{2}{B}",
        &["Goblin", "Soldier"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().other()).optional()],
            // The creature's controller and power are as it last existed on
            // the battlefield (rule 608.2h).
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::amass(
                    PlayerRef::ControllerOfTarget(0),
                    "Goblin",
                    Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                ),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::in_zone(FilterZone::Any).you_control(),
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("When Azog enters, destroy up to one other target creature. Its controller amasses Goblins X, where X is that creature's power. If you controlled that creature, draw a card."),
    )
}
