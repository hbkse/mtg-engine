use crate::helpers::*;
use crate::ids::FEASTING_TROLL_KING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Feasting Troll King: Vigilance, trample
// When this creature enters, if you cast it from your hand, create three Food tokens. (They're artifacts with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Sacrifice three Foods: Return this card from your graveyard to the battlefield. Activate only during your turn.
pub fn card() -> CardDefinition {
    let food = || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Food").you_control());
    CardDefinition::creature(
        FEASTING_TROLL_KING,
        "Feasting Troll King",
        "{2}{G}{G}{G}{G}",
        &["Troll", "Noble"],
        7,
        6,
    )
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::CastFromHand,
            vec![],
            Effect::create_tokens(token("eld", token_ids::FOOD), 3),
        )
        .with_text("When this creature enters, if you cast it from your hand, create three Food tokens."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            condition: Some(Condition::YourTurn),
            ..ActivatedAbility::new(
                vec![food(), food(), food()],
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            )
        })
        .with_text("Sacrifice three Foods: Return this card from your graveyard to the battlefield. Activate only during your turn."),
    )
}
