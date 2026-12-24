use crate::ids::RIVERS_GRASP;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// River's Grasp: If {U} was spent to cast this spell, return up to one target creature to its owner's hand. If {B} was spent to cast this spell, target player reveals their hand, you choose a nonland card from it, then that player discards that card. (Do both if {U}{B} was spent.)
pub fn card() -> CardDefinition {
    // Rule 601.2h: judged on resolution, from the mana spent on the spell.
    let spent = |kind: ManaType| Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::ManaOfTypeSpentToCast(kind),
        },
        n: 1,
    };
    let hand = || ObjectFilter::card_in_hand().controlled_by_target(1);
    CardDefinition::sorcery(RIVERS_GRASP, "River's Grasp", "{3}{U/B}").spell(
        vec![TargetSpec::creature().optional(), TargetSpec::player()],
        Effect::seq(vec![
            Effect::when(
                spent(ManaType::Blue),
                Effect::ReturnToHand(Objects::Target(0)),
            ),
            Effect::when(
                spent(ManaType::Black),
                Effect::seq(vec![
                    Effect::Reveal(Objects::Matching(hand())),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Target(1)),
                        filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Graveyard,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ]),
            ),
        ]),
    )
}
