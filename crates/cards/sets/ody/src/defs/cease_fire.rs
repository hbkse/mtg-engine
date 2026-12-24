use crate::ids::CEASE_FIRE;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cease-Fire: Target player can't cast creature spells this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CEASE_FIRE, "Cease-Fire", "{2}{W}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::player_gets(
                PlayerRef::Target(0),
                StaticAbility::CantCast {
                    spells: ObjectFilter::spell().with_type(CardType::Creature),
                    casters: Who::You,
                },
            ),
            Effect::draw(1),
        ]),
    )
}
