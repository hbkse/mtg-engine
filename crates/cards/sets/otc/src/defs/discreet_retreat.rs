use crate::helpers::*;
use crate::ids::DISCREET_RETREAT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Discreet Retreat: Enchant land
// Enchanted land has "{T}: Add two mana of any one color. Spend this mana only to cast outlaw spells or activate abilities of outlaw sources." (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
// Whenever you cast your first outlaw spell each turn, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DISCREET_RETREAT,
        "Discreet Retreat",
        "{3}{B}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 2,
            },
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with(outlaw())),
                // An outlaw source in any zone (a card in hand or a graveyard).
                abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any).with(outlaw())),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        })),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell().with(outlaw()), 1),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("Whenever you cast your first outlaw spell each turn, you draw a card and you lose 1 life."),
    )
}
