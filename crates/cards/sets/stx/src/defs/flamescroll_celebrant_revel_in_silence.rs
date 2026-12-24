use crate::helpers::*;
use crate::ids::FLAMESCROLL_CELEBRANT_REVEL_IN_SILENCE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Flamescroll Celebrant: Whenever an opponent activates an ability that isn't a mana ability, this creature deals 1 damage to that player.
// {1}{R}: This creature gets +2/+0 until end of turn.
// // Revel in Silence: Your opponents can't cast spells or activate planeswalkers' loyalty abilities this turn.
// Exile Revel in Silence.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMESCROLL_CELEBRANT_REVEL_IN_SILENCE,
        "Flamescroll Celebrant",
        "{1}{R}",
        &["Human", "Shaman"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::activates_ability(Who::Opponent, false),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever an opponent activates an ability that isn't a mana ability, this creature deals 1 damage to that player."),
    )
    .with_ability(
        Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(2, 0))
            .with_text("{1}{R}: This creature gets +2/+0 until end of turn."),
    )
    .with_modal_back_face(
        CardDefinition::instant(
            FLAMESCROLL_CELEBRANT_REVEL_IN_SILENCE,
            "Revel in Silence",
            "{W}{W}",
        )
        .spell(
            vec![],
            Effect::seq(vec![
                // Rules 113.1b / 101.2: abilities the opponents have this
                // turn.
                Effect::player_gets(
                    PlayerRef::EachOpponent,
                    StaticAbility::CantCast {
                        spells: ObjectFilter::spell(),
                        casters: Who::You,
                    },
                ),
                // Rule 606.3: loyalty abilities.
                Effect::player_gets(
                    PlayerRef::EachOpponent,
                    StaticAbility::cant_be_activated(
                        ObjectFilter::permanent().with_type(CardType::Planeswalker),
                    )
                    .only_loyalty_abilities()
                    .only_by(Who::You),
                ),
                Effect::exile(Objects::This),
            ]),
        ),
    )
}
