use crate::helpers::*;
use crate::ids::RUKARUMEL_BIOLOGIST;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rukarumel, Biologist: As Rukarumel enters, choose a creature type.
// Slivers you control and nontoken creatures you control are the chosen type in addition to their other creature types. The same is true for creature spells you control and creature cards you own that aren't on the battlefield.
// {3}, {T}: Create a 1/1 colorless Sliver creature token.
pub fn card() -> CardDefinition {
    // Rules 205.3m, 613.1d: one static per place the objects can be.
    let is_chosen_type = |filter: ObjectFilter| {
        Ability::Static(StaticAbility::SetCharacteristics {
            filter,
            changes: CharacteristicChanges {
                add_chosen_type: true,
                ..Default::default()
            },
        })
    };
    let your_creature_cards =
        |zone: ObjectFilter| is_chosen_type(zone.with_type(CardType::Creature).you_own());
    CardDefinition::creature(
        RUKARUMEL_BIOLOGIST,
        "Rukarumel, Biologist",
        "{W}{U}{B}{R}{G}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
    // A Sliver you control needn't be a creature or a card.
    .with_ability(is_chosen_type(
        ObjectFilter::permanent().you_control().any_of(vec![
            ObjectFilter::permanent().subtype("Sliver"),
            ObjectFilter::creature().token(false),
        ]),
    ))
    .with_ability(is_chosen_type(
        ObjectFilter::spell()
            .with_type(CardType::Creature)
            .you_control(),
    ))
    // Rule 108.2: a spell cast from a card you own is a creature card
    // you own that isn't on the battlefield, whoever controls it.
    .with_ability(your_creature_cards(
        ObjectFilter::spell().represented_by_card(),
    ))
    .with_ability(your_creature_cards(ObjectFilter::card_in_hand()))
    .with_ability(your_creature_cards(ObjectFilter::card_in_library()))
    .with_ability(your_creature_cards(ObjectFilter::card_in_graveyard()))
    .with_ability(your_creature_cards(ObjectFilter::card_in_exile()))
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![],
            Effect::create_tokens(token("cmm", token_ids::SLIVER), 1),
        )
        .with_text("{3}, {T}: Create a 1/1 colorless Sliver creature token."),
    )
}
