use crate::helpers::*;
use crate::ids::LILIANAS_DEFEAT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Liliana's Defeat: Destroy target black creature or black planeswalker. If that permanent was a Liliana planeswalker, her controller loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LILIANAS_DEFEAT, "Liliana's Defeat", "{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .any_type(&[CardType::Creature, CardType::Planeswalker])
                .color(Color::Black),
        )],
        Effect::seq(vec![
            // Rule 608.2h: judged as it last existed.
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: planeswalker().subtype("Liliana"),
                },
                lose(3, PlayerRef::ControllerOfTarget(0)),
            ),
            Effect::Destroy(Objects::Target(0)),
        ]),
    )
}
