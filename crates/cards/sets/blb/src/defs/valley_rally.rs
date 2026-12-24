use crate::helpers::*;
use crate::ids::VALLEY_RALLY;
use mtg_engine_core::ability::Keyword::FirstStrike;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::TargetSpec;

// Valley Rally: Gift a Food (You may promise an opponent a gift as you cast this spell. If you do, they create a Food token before its other effects. It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Creatures you control get +2/+0 until end of turn. If the gift was promised, target creature you control gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VALLEY_RALLY, "Valley Rally", "{2}{R}")
        .gift(Gift::Food)
        .spell(
            vec![TargetSpec::object(creatures_you_control()).if_gift_promised()],
            Effect::seq(vec![
                pump_team(2, 0),
                Effect::when(
                    Condition::GiftPromised,
                    Effect::gain_keyword(Objects::Target(0), FirstStrike),
                ),
            ]),
        )
}
