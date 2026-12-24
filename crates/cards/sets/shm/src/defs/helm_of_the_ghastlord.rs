use crate::helpers::*;
use crate::ids::HELM_OF_THE_GHASTLORD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Helm of the Ghastlord: Enchant creature
// As long as enchanted creature is blue, it gets +1/+1 and has "Whenever this creature deals damage to an opponent, draw a card."
// As long as enchanted creature is black, it gets +1/+1 and has "Whenever this creature deals damage to an opponent, that player discards a card."
pub fn card() -> CardDefinition {
    let is = |color: Color| Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::creature().color(color),
    };
    let boost = || StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    };
    let damage_to_opponent = || {
        Trigger::deals_damage(
            ObjectFilter::attached_self(),
            None,
            DamageRecipient::Player(Who::Opponent),
        )
    };
    CardDefinition::aura(
        HELM_OF_THE_GHASTLORD,
        "Helm of the Ghastlord",
        "{3}{U/B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::as_long_as(is(Color::Blue), boost()))
    .with_ability(Ability::as_long_as(
        is(Color::Blue),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(damage_to_opponent(), vec![], Effect::draw(1))
                    .with_text("Whenever this creature deals damage to an opponent, draw a card."),
            ),
        },
    ))
    .with_ability(Ability::as_long_as(is(Color::Black), boost()))
    .with_ability(Ability::as_long_as(
        is(Color::Black),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    damage_to_opponent(),
                    vec![],
                    discard_for(1, PlayerRef::Triggering),
                )
                .with_text("Whenever this creature deals damage to an opponent, that player discards a card."),
            ),
        },
    ))
}
