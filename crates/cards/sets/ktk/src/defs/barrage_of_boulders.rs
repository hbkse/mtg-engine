use crate::helpers::*;
use crate::ids::BARRAGE_OF_BOULDERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Barrage of Boulders: Barrage of Boulders deals 1 damage to each creature you don't control.
// Ferocious — If you control a creature with power 4 or greater, creatures can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BARRAGE_OF_BOULDERS, "Barrage of Boulders", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(opponents_creatures()),
                amount: Amount::Fixed(1),
            },
            // Rule 611.2c: a rules change, covering creatures that arrive later.
            Effect::when(
                ferocious(),
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                    filter: ObjectFilter::creature(),
                    restriction: Restriction::CantBlock,
                })]),
            ),
        ]),
    )
}
