use crate::helpers::*;
use crate::ids::EVELYN_THE_COVETOUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Evelyn, the Covetous: Flash
// Whenever Evelyn or another Vampire you control enters, exile the top card of each player's library with a collection counter on it.
// Once each turn, you may play a card from exile with a collection counter on it if it was exiled by an ability you controlled, and you may spend mana as though it were mana of any color to cast it.
pub fn card() -> CardDefinition {
    let collected = || {
        ObjectFilter::card_in_exile()
            .for_any_player()
            .with_counter(named("collection"))
            .exiled_by_your_ability()
    };
    CardDefinition::creature(EVELYN_THE_COVETOUS, "Evelyn, the Covetous", "{2}{U/B}{B}{B/R}", &["Vampire", "Rogue"], 2, 5)
        .legendary()
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_enters(),
                    Trigger::enters(
                        ObjectFilter::permanent()
                            .subtype("Vampire")
                            .you_control()
                            .other(),
                    ),
                ]),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::EachPlayer,
                        count: Box::new(Amount::Fixed(1)),
                    })
                    .named("exiled"),
                    put_counters(Objects::named("exiled"), named("collection"), 1),
                ]),
            )
            .with_text("Whenever Evelyn or another Vampire you control enters, exile the top card of each player's library with a collection counter on it."),
        )
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            filter: collected(),
            cast_only: false,
            free: false,
            once_per_type: false,
            condition: Some(Condition::PermissionUnusedThisTurn),
            additional_costs: vec![],
            life_for_mana_value: false,
            exiled_instead_of_graveyard: false,
        }))
        // "To cast it": the card played with this turn's permission.
        .with_ability(Ability::Static(StaticAbility::Conditional {
            condition: Condition::PermissionUnusedThisTurn,
            ability: Box::new(StaticAbility::AnyColorForSpells {
                spells: collected(),
            }),
        }))
}
