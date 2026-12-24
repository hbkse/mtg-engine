use crate::helpers::*;
use crate::ids::ROILING_HORROR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Roiling Horror: Roiling Horror's power and toughness are each equal to your life total minus the life total of an opponent with the most life.
// Suspend X—{X}{B}{B}{B}. X can't be 0. (Rather than cast this card from your hand, you may pay {X}{B}{B}{B} and exile it with X time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
// Whenever a time counter is removed from this card while it's exiled, target player loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    let difference = || {
        Amount::Minus(
            Box::new(Amount::LifeOf(PlayerRef::Controller)),
            Box::new(Amount::GreatestForPlayers {
                players: PlayerRef::EachOpponent,
                amount: Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
            }),
        )
    };
    CardDefinition::creature(ROILING_HORROR, "Roiling Horror", "{3}{B}{B}", &["Horror"], 0, 0)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: difference(),
                toughness: difference(),
            },
        ))
        .suspend_x("{X}{B}{B}{B}")
        .with_ability(
            Ability::triggered_in_exile(
                Trigger::a_counter_removed(ObjectFilter::card_in_exile().this(), CounterKind::time()),
                None,
                vec![TargetSpec::player()],
                Effect::seq(vec![lose(1, PlayerRef::Target(0)), Effect::gain_life(1)]),
            )
            .with_text("Whenever a time counter is removed from this card while it's exiled, target player loses 1 life and you gain 1 life."),
        )
}
