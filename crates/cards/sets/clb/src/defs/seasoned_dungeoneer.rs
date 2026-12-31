use crate::ids::SEASONED_DUNGEONEER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Seasoned Dungeoneer: When this creature enters, you take the initiative.
// Whenever you attack, target attacking Cleric, Rogue, Warrior, or Wizard gains protection from creatures until end of turn. It explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on the creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEASONED_DUNGEONEER,
        "Seasoned Dungeoneer",
        "{3}{W}",
        &["Human", "Warrior"],
        3,
        4,
    )
    .with_ability(Ability::when_enters(Effect::take_the_initiative()).with_text("When this creature enters, you take the initiative."))
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .attacking()
                    .subtype("Cleric")
                    .subtype("Rogue")
                    .subtype("Warrior")
                    .subtype("Wizard"),
            )],
            Effect::seq(vec![
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::ProtectionFrom(
                        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
                    ),
                ),
                Effect::explores(Objects::Target(0)),
            ]),
        )
        .with_text("Whenever you attack, target attacking Cleric, Rogue, Warrior, or Wizard gains protection from creatures until end of turn. It explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on the creature, then put the card back or put it into your graveyard.)"),
    )
}
