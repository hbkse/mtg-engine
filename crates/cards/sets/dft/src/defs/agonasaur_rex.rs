use crate::helpers::*;
use crate::ids::AGONASAUR_REX;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Agonasaur Rex: Trample
// Cycling {2}{G} ({2}{G}, Discard this card: Draw a card.)
// When you cycle this card, put two +1/+1 counters on up to one target creature or Vehicle. It gains trample and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AGONASAUR_REX, "Agonasaur Rex", "{3}{G}{G}", &["Dinosaur"], 8, 8)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::cycling("{2}{G}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![TargetSpec::object(creature_or_vehicle()).optional()],
                Effect::seq(vec![
                    plus_one(Objects::Target(0), 2),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
                ]),
            )
            .with_text("When you cycle this card, put two +1/+1 counters on up to one target creature or Vehicle. It gains trample and indestructible until end of turn."),
        )
}
