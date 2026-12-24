use crate::helpers::*;
use crate::ids::SWORD_OF_FEAST_AND_FAMINE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Sword of Feast and Famine: Equipped creature gets +2/+2 and has protection from black and from green.
// Whenever equipped creature deals combat damage to a player, that player discards a card and you untap all lands you control.
// Equip {2}
pub fn card() -> CardDefinition {
    let protection = |c: Color| {
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ProtectionFrom(
                ObjectFilter::in_zone(FilterZone::Any).color(c),
            )),
        })
    };
    CardDefinition::equipment(
        SWORD_OF_FEAST_AND_FAMINE,
        "Sword of Feast and Famine",
        "{3}",
        "{2}",
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(protection(Color::Black))
    .with_ability(protection(Color::Green))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::seq(vec![
                discard_for(1, PlayerRef::Triggering),
                Effect::Untap(Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                )),
            ]),
        )
        .with_text("Whenever equipped creature deals combat damage to a player, that player discards a card and you untap all lands you control."),
    )
}
