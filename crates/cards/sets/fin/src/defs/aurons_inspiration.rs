use crate::helpers::*;
use crate::ids::AURONS_INSPIRATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Auron's Inspiration: Attacking creatures get +2/+0 until end of turn.
// Flashback {2}{W}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(AURONS_INSPIRATION, "Auron's Inspiration", "{2}{W}")
        .spell(
            vec![],
            pump_all(ObjectFilter::creature().attacking(), Amount::Fixed(2)),
        )
        .with_ability(Ability::flashback("{2}{W}{W}"))
}
