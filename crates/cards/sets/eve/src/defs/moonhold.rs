use crate::ids::MOONHOLD;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Moonhold: Target player can't play lands this turn if {R} was spent to cast this spell and can't cast creature spells this turn if {W} was spent to cast this spell. (Do both if {R}{W} was spent.)
pub fn card() -> CardDefinition {
    // Rule 601.2h: judged on resolution, from the mana spent on the spell.
    let spent = |kind: ManaType| Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::ManaOfTypeSpentToCast(kind),
        },
        n: 1,
    };
    let gets = |ability: StaticAbility| Effect::player_gets(PlayerRef::Target(0), ability);
    CardDefinition::instant(MOONHOLD, "Moonhold", "{2}{R/W}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::when(
                spent(ManaType::Red),
                gets(StaticAbility::cant_play_lands(Who::You)),
            ),
            Effect::when(
                spent(ManaType::White),
                gets(StaticAbility::CantCast {
                    spells: ObjectFilter::spell().with_type(CardType::Creature),
                    casters: Who::You,
                }),
            ),
        ]),
    )
}
