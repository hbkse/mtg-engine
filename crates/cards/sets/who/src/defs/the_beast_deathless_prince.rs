use crate::helpers::*;
use crate::ids::THE_BEAST_DEATHLESS_PRINCE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// The Beast, Deathless Prince: When you cast this spell, gain control of target creature until end of turn. Untap it. It gains menace and haste until end of turn.
// The Beast enters tapped with six stun counters on it. (If it would become untapped, remove a stun counter from it instead.)
// Whenever a creature deals combat damage to its owner, untap The Beast and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_BEAST_DEATHLESS_PRINCE, "The Beast, Deathless Prince", "{2}{B}{R}", &["Demon"], 6, 6)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    },
                    Effect::Untap(Objects::Target(0)),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Menace),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                ]),
            )
            .with_text("When you cast this spell, gain control of target creature until end of turn. Untap it. It gains menace and haste until end of turn."),
        )
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: stun(),
            count: Amount::Fixed(6),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                // "Its owner": you, dealt damage by a creature you own, or
                // an opponent, by one they own.
                Trigger::AnyOf(vec![
                    Trigger::deals_damage(
                        ObjectFilter::creature().you_own(),
                        Some(true),
                        DamageRecipient::Player(Who::You),
                    ),
                    Trigger::deals_damage(
                        ObjectFilter::creature().owned_by(ControllerFilter::Opponent),
                        Some(true),
                        DamageRecipient::Player(Who::Opponent),
                    ),
                ]),
                vec![],
                Effect::seq(vec![Effect::Untap(Objects::This), Effect::draw(1)]),
            )
            .with_text("Whenever a creature deals combat damage to its owner, untap The Beast and draw a card."),
        )
}
