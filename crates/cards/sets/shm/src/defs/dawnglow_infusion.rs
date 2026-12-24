use crate::ids::DAWNGLOW_INFUSION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Dawnglow Infusion: You gain X life if {G} was spent to cast this spell and X life if {W} was spent to cast this spell. (Do both if {G}{W} was spent.)
pub fn card() -> CardDefinition {
    // Rule 601.2h: judged on resolution from the mana spent on the spell.
    let spent = |kind: ManaType| Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::ManaOfTypeSpentToCast(kind),
        },
        n: 1,
    };
    let gain = || Effect::GainLife {
        player: PlayerRef::Controller,
        amount: Amount::X,
    };
    CardDefinition::sorcery(DAWNGLOW_INFUSION, "Dawnglow Infusion", "{X}{G/W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::when(spent(ManaType::Green), gain()),
            Effect::when(spent(ManaType::White), gain()),
        ]),
    )
}
