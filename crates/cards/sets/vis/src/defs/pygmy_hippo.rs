use crate::ids::PYGMY_HIPPO;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Pygmy Hippo: Whenever this creature attacks and isn't blocked, you may have defending player activate a mana ability of each land they control and lose all unspent mana. If you do, this creature assigns no combat damage this turn and at the beginning of your next main phase this turn, you add an amount of {C} equal to the amount of mana that player lost this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PYGMY_HIPPO, "Pygmy Hippo", "{G}{U}", &["Hippo"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::ActivateManaAbilityOfEach {
                        player: PlayerRef::DefendingPlayer,
                        what: ObjectFilter::permanent().with_type(CardType::Land),
                    },
                    Effect::LoseUnspentMana(PlayerRef::DefendingPlayer).named("lost"),
                    Effect::SetX(Amount::named("lost")),
                    // Rule 510.1a.
                    Effect::restrict(Objects::This, Restriction::AssignsNoCombatDamage),
                    Effect::Delayed {
                        at: DelayedAt::NextTime(Box::new(Trigger::AnyOf(vec![
                            Trigger::step_begins(Step::PrecombatMain, Who::You),
                            Trigger::step_begins(Step::PostcombatMain, Who::You),
                        ]))),
                        effect: Box::new(Effect::produce(ManaProduce::ChoiceCounted {
                            options: vec![ManaType::Colorless],
                            count: Amount::X,
                        })),
                        targets: vec![],
                        this_turn: true,
                    },
                ])),
            },
        )
        .with_text("Whenever this creature attacks and isn't blocked, you may have defending player activate a mana ability of each land they control and lose all unspent mana. If you do, this creature assigns no combat damage this turn and at the beginning of your next main phase this turn, you add an amount of {C} equal to the amount of mana that player lost this way."),
    )
}
