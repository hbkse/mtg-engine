use crate::ids::EMBER_SWALLOWER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ember Swallower: {5}{R}{R}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)
// When this creature becomes monstrous, each player sacrifices three lands of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EMBER_SWALLOWER, "Ember Swallower", "{2}{R}{R}", &["Elemental"], 4, 5)
        .with_ability(Ability::monstrosity(3, "{5}{R}{R}"))
        .with_ability(
            Ability::triggered(
                Trigger::becomes_monstrous(ObjectFilter::attached_self()),
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachPlayer,
                    filter: ObjectFilter::permanent().with_type(CardType::Land),
                    count: Amount::Fixed(3),
                },
            )
            .with_text("When this creature becomes monstrous, each player sacrifices three lands of their choice."),
        )
}
