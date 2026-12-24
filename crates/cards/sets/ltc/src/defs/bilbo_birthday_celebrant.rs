use crate::helpers::*;
use crate::ids::BILBO_BIRTHDAY_CELEBRANT;
use mtg_engine_core::ability::{
    Ability, ActivatedAbility, Cost, Instead, ProposedEvent, StaticAbility, Who,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Bilbo, Birthday Celebrant: If you would gain life, you gain that much life plus 1 instead.
// {2}{W}{B}{G}, {T}, Exile Bilbo: Search your library for any number of creature cards, put them onto the battlefield, then shuffle. Activate only if you have 111 or more life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BILBO_BIRTHDAY_CELEBRANT, "Bilbo, Birthday Celebrant", "{W}{B}{G}", &["Halfling", "Rogue"], 2, 3)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::You),
            instead: Instead::Plus(Amount::Fixed(1)),
        }))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::AmountAtLeast {
                    amount: Amount::LifeOf(PlayerRef::Controller),
                    n: 111,
                }),
                ..ActivatedAbility::new(
                    vec![mana("{2}{W}{B}{G}"), Cost::Tap, Cost::ExileThis],
                    vec![],
                    Effect::search_library(
                        ObjectFilter::card_in_library().with_type(CardType::Creature),
                        u32::MAX,
                        CardDestination::Battlefield,
                    ),
                )
            })
            .with_text("{2}{W}{B}{G}, {T}, Exile Bilbo: Search your library for any number of creature cards, put them onto the battlefield, then shuffle. Activate only if you have 111 or more life."),
        )
}
