use crate::ids::LIVING_LORE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Living Lore: As this creature enters, exile an instant or sorcery card from your graveyard.
// Living Lore's power and toughness are each equal to the exiled card's mana value.
// Whenever this creature deals combat damage, you may sacrifice it. If you do, you may cast the exiled card without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LIVING_LORE, "Living Lore", "{3}{U}", &["Avatar"], 0, 0)
        .star_pt(true, true)
        // Rules 614.13, 609.3: exactly one, if there is one.
        .with_ability(Ability::as_enters_exile_exactly(
            ObjectFilter::card_in_graveyard()
                .you_control()
                .any_type(&[CardType::Instant, CardType::Sorcery]),
            Amount::Fixed(1),
        ))
        // Rules 604.3, 607.2a.
        .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
            power: Amount::Aggregate {
                over: Objects::ExiledWithThis,
                what: Aggregate::TotalManaValue,
            },
            toughness: Amount::Aggregate {
                over: Objects::ExiledWithThis,
                what: Aggregate::TotalManaValue,
            },
        }))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Anything,
                ),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::attached_self(),
                    },
                    // Rule 607.2a: the card it exiled, as it last existed.
                    then: Some(Box::new(
                        Effect::cast_any_number(Objects::ExiledWithThis, true).cast_up_to(1),
                    )),
                    otherwise: None,
                },
            )
            .with_text("Whenever this creature deals combat damage, you may sacrifice it. If you do, you may cast the exiled card without paying its mana cost."),
        )
}
