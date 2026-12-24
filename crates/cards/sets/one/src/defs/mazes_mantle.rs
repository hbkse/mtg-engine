use crate::ids::MAZES_MANTLE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Maze's Mantle: Flash
// Enchant creature
// When this Aura enters, if enchanted creature has toxic, that creature gains hexproof until end of turn.
// Enchanted creature gets +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(MAZES_MANTLE, "Maze's Mantle", "{2}{G}", ObjectFilter::creature())
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::Matches {
                    what: Objects::Attached,
                    filter: ObjectFilter::permanent().with_toxic(),
                },
                vec![],
                Effect::gain_keyword(Objects::Attached, Keyword::Hexproof),
            )
            .with_text("When this Aura enters, if enchanted creature has toxic, that creature gains hexproof until end of turn."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
}
