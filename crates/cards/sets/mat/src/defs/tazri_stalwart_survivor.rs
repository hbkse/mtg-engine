use crate::helpers::*;
use crate::ids::TAZRI_STALWART_SURVIVOR;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Tazri, Stalwart Survivor: Each creature you control has "{T}: Add one mana of any of this creature's colors. Spend this mana only to activate an ability of a creature. Activate only if this creature has another activated ability."
// {W}{U}{B}{R}{G}, {T}: Mill five cards. Put all creature cards with activated abilities that aren't mana abilities from among the milled cards into your hand.
pub fn card() -> CardDefinition {
    // Rules 106.1a / 106.5: one mana of a color it has (none if it's
    // colorless); 106.6: the restriction; 602.5b: "has another activated
    // ability", this one counted among them.
    let colors_mana = Ability::Activated(ActivatedAbility {
        mana_ability: true,
        condition: Some(Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().with_activated_abilities(2, true),
        }),
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::AnyCombination {
                    count: Amount::Fixed(1),
                    options: all_colors(),
                    colors_of: Some(ObjectFilter::attached_self()),
                },
                restriction: Some(ManaRestriction {
                    abilities_of: Some(ObjectFilter::creature()),
                    ..ManaRestriction::default()
                }),
                rider: None,
                persistent: false,
            },
        )
    });
    CardDefinition::creature(
        TAZRI_STALWART_SURVIVOR,
        "Tazri, Stalwart Survivor",
        "{2}{W}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .legendary()
    // Rule 613.1f.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control(),
        ability: Box::new(colors_mana),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{W}{U}{B}{R}{G}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(5),
                }.named("milled"),
                // Rule 701.17a: the milled cards are the ones just moved.
                Effect::ReturnToHand(Objects::Matching(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .with_type(CardType::Creature)
                        .with_activated_abilities(1, false)
                        .among(Objects::named("milled")),
                )),
            ]),
        )
        .with_text("{W}{U}{B}{R}{G}, {T}: Mill five cards. Put all creature cards with activated abilities that aren't mana abilities from among the milled cards into your hand."),
    )
}
