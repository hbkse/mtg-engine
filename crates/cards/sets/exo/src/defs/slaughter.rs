use crate::ids::SLAUGHTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Slaughter: Buyback—Pay 4 life. (You may pay 4 life in addition to any other costs as you cast this spell. If you do, put this card into your hand as it resolves.)
// Destroy target nonblack creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SLAUGHTER, "Slaughter", "{2}{B}{B}")
        .with_ability(Ability::buyback_with(vec![Cost::PayLife(4)]))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        )
}
