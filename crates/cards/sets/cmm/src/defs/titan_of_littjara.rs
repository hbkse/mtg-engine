use crate::helpers::*;
use crate::ids::TITAN_OF_LITTJARA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Titan of Littjara: As this creature enters, choose a creature type.
// This creature is the chosen type in addition to its other types.
// Whenever this creature enters or attacks, you may draw a card for each other creature you control that shares a creature type with it. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TITAN_OF_LITTJARA, "Titan of Littjara", "{4}{U}{U}", &["Illusion"], 6, 6)
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                add_chosen_type: true,
                ..Default::default()
            },
        }))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![],
                may(Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        // Rule 608.2h: its types as it is or last existed.
                        count: count(creatures_you_control().other().shares(
                            SharedQuality::CreatureType,
                            ObjectFilter::permanent().among(Objects::This),
                        )),
                    }
                    .named("drawn"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("drawn"),
                            n: 1,
                        },
                        discard(1),
                    ),
                ])),
            )
            .with_text("Whenever this creature enters or attacks, you may draw a card for each other creature you control that shares a creature type with it. If you do, discard a card."),
        )
}
