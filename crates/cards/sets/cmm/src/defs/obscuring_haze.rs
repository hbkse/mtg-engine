use crate::helpers::*;
use crate::ids::OBSCURING_HAZE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Obscuring Haze: If you control a commander, you may cast this spell without paying its mana cost.
// Prevent all damage that would be dealt this turn by creatures your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OBSCURING_HAZE, "Obscuring Haze", "{2}{G}")
        // Rules 118.9, 903.3: anyone's commander will do (ruling); outside a
        // Commander game there is none.
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: Some(you_control_one(ObjectFilter::permanent().commander())),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            // Rules 615.1a, 611.2c: covers creatures that arrive later too.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: None,
                to: None,
                to_player: None,
                from: Some(opponents_creatures()),
                amount: Default::default(),
                then: None,
            })]),
        )
}
