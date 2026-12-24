use crate::helpers::*;
use crate::ids::NEXT_OF_KIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Next of Kin: Enchant creature
// When enchanted creature dies, you may put a creature card you own with lesser mana value from your hand or from the command zone onto the battlefield. If you do, return this card to the battlefield attached to that creature at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(NEXT_OF_KIN, "Next of Kin", "{2}{G}", ObjectFilter::creature()).with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(
                        [FilterZone::Hand, FilterZone::Command]
                            .map(|zone| ObjectFilter::in_zone(zone).you_own())
                            .to_vec(),
                    )),
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .with_type(CardType::Creature)
                        .max_mana_value_amount(Amount::Plus(
                            Box::new(Amount::Quantity {
                                of: Objects::Triggering,
                                what: Quantity::ManaValue,
                            }),
                            -1,
                        )),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("entered"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("entered"),
                        n: 1,
                    },
                    at_next_end_step(Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: Some(Objects::named("entered")),
                    }),
                ),
            ]),
        )
        .with_text("When enchanted creature dies, you may put a creature card you own with lesser mana value from your hand or from the command zone onto the battlefield. If you do, return this card to the battlefield attached to that creature at the beginning of the next end step."),
    )
}
