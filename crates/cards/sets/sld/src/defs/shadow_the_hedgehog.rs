use crate::helpers::*;
use crate::ids::SHADOW_THE_HEDGEHOG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shadow the Hedgehog: Haste
// Whenever Shadow the Hedgehog or another creature you control with flash or haste dies, draw a card.
// Chaos Control — Each spell you cast has split second if mana from an artifact was spent to cast it. (As long as it's on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHADOW_THE_HEDGEHOG, "Shadow the Hedgehog", "{B}{B}{R}{R}", &["Hedgehog", "Mercenary"], 4, 2)
        .legendary()
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    creatures_you_control().other().with_keyword(Keyword::Flash),
                    creatures_you_control().other().with_keyword(Keyword::Haste),
                ])),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever Shadow the Hedgehog or another creature you control with flash or haste dies, draw a card."),
        )
        // Rule 702.61a: judged as the spell is on the stack, its costs paid.
        .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell().amount_for_it_at_least(
                Amount::Quantity {
                    of: Objects::Affected,
                    what: Quantity::ManaFromSourcesSpentToCast(
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                    ),
                },
                1,
            ),
            ability: Box::new(Ability::Keyword(Keyword::SplitSecond)),
        }))
}
