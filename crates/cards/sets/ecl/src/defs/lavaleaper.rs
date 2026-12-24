use crate::ids::LAVALEAPER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*, Supertype};
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Lavaleaper: All creatures have haste.
// Whenever a player taps a basic land for mana, that player adds one mana of any type that land produced.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LAVALEAPER, "Lavaleaper", "{3}{R}", &["Elemental"], 4, 4)
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature(),
            ability: Box::new(Ability::Keyword(Haste)),
        }))
        .with_ability(
            // Rule 605.1b: a triggered mana ability.
            Ability::triggered(
                Trigger::TappedForMana(
                    ObjectFilter::permanent()
                        .supertype(Supertype::Basic)
                        .with_type(Land),
                ),
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::ControllerOf(That::Triggering),
                    effect: Box::new(Effect::produce(ManaProduce::OneOfTypesProduced)),
                },
            )
            .with_text("Whenever a player taps a basic land for mana, that player adds one mana of any type that land produced."),
        )
}
