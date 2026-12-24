use crate::helpers::*;
use crate::ids::BLIGHT_KEEPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blight Keeper: Flying
// {7}{B}, {T}, Sacrifice this creature: Target opponent loses 4 life and you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLIGHT_KEEPER, "Blight Keeper", "{B}", &["Bat", "Imp"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{7}{B}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    lose(4, PlayerRef::Target(0)),
                    Effect::gain_life(4),
                ]),
            )
            .with_text("{7}{B}, {T}, Sacrifice this creature: Target opponent loses 4 life and you gain 4 life."),
        )
}
