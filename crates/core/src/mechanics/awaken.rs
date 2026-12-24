//! Awaken (rule 702.113): "Awaken N—[cost]" means "You may cast this spell
//! by paying [cost] rather than its mana cost" and "If you chose to pay
//! this spell's awaken cost, choose a target land you control. When the
//! spell resolves, put N +1/+1 counters on that land and it becomes a 0/0
//! Elemental creature with haste. It's still a land." (702.113a).
//!
//! Built from existing pieces: the card's printed alternative cost
//! (`Ability::AlternativeCost`, chosen with `AlternativeCost::Printed`;
//! 118.9), a target spec chosen only when that cost is paid
//! (`TargetSpec::if_awakened`, filtered where the spell's targets are
//! announced, 601.2c / 702.113b) and the land effect after the spell's own
//! (`Effect::awaken_land`, under `Condition::awaken_cost_paid`). The change
//! to the land has no duration (611.2a). A land target that's illegal as
//! the spell resolves is simply not affected (608.2b); if every target is
//! illegal, the spell doesn't resolve (608.2b).

use crate::ability::Ability;
use crate::action::AlternativeCost;
use crate::card::{CardDefinition, CardType};
use crate::effect::{Amount, CharacteristicChanges, Condition, Effect, Objects};
use crate::mana::ManaCost;
use crate::object::CounterKind;
use crate::state::ContinuousEffectKind;
use crate::target::{ObjectFilter, TargetSpec};

impl CardDefinition {
    /// "Awaken N—[cost]" (rule 702.113a), after the card's `.spell(..)`:
    /// the alternative cost, the land target after the spell's own targets,
    /// and the land effect after the spell's own effect.
    pub fn awaken(mut self, n: u32, cost: &str) -> Self {
        let spell = self
            .abilities
            .iter_mut()
            .rev()
            .find_map(|a| match a {
                Ability::Spell(sa) => Some(sa),
                _ => None,
            })
            .expect("awaken goes after the spell's text");
        // A new instance of the word "target" (rule 115.3), after the
        // spell's own ones (601.2c: an "up to N" before it gets its places).
        let mut targets = std::mem::take(&mut spell.targets);
        targets.push(
            TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )
            .separate_word()
            .if_awakened(),
        );
        spell.targets = TargetSpec::places(targets);
        let land = spell.targets.len() - 1;
        let effect = std::mem::replace(&mut spell.effect, Effect::seq(vec![]));
        spell.effect = Effect::seq(vec![
            effect,
            Effect::when(
                Condition::awaken_cost_paid(),
                Effect::awaken_land(n, Objects::Target(land)),
            ),
        ]);
        self.abilities.push(Ability::AlternativeCost {
            cost: ManaCost::parse(cost).expect("bad awaken cost"),
            condition: None,
            additional: vec![],
            spend_only_mana_from: None,
        });
        self
    }
}

impl Effect {
    /// "Put N +1/+1 counters on [land] and it becomes a 0/0 Elemental
    /// creature with haste. It's still a land." (rule 702.113a; also the
    /// text of cards without the keyword). No duration (611.2a).
    pub fn awaken_land(n: u32, what: Objects) -> Effect {
        Effect::seq(vec![
            Effect::PutCounters {
                on: what.clone(),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(n as i32),
            },
            Effect::Continuous {
                what,
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Elemental".into()],
                    set_base_pt: Some((0, 0)),
                    add_abilities: vec![Ability::Keyword(crate::ability::Keyword::Haste)],
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        ])
    }
}

impl Condition {
    /// "If its awaken cost was paid" (rule 702.113a): the spell was cast
    /// for its printed alternative cost, which on a card with awaken is its
    /// awaken cost.
    pub fn awaken_cost_paid() -> Condition {
        Condition::AlternativeCostPaid(AlternativeCost::Printed)
    }
}
