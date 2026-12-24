use crate::ids::ARDYN_THE_USURPER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword::*, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Ardyn, the Usurper: Demons you control have menace, lifelink, and haste.
// Starscourge — At the beginning of combat on your turn, exile up to one target creature card from a graveyard. If you exiled a card this way, create a token that's a copy of that card, except it's a 5/5 black Demon.
pub fn card() -> CardDefinition {
    let demons = || ObjectFilter::permanent().you_control().subtype("Demon");
    CardDefinition::creature(
        ARDYN_THE_USURPER,
        "Ardyn, the Usurper",
        "{5}{B}{B}{B}",
        &["Elder", "Human", "Noble"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::grant(demons(), Menace))
    .with_ability(Ability::grant(demons(), Lifelink))
    .with_ability(Ability::grant(demons(), Haste))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )
            .optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("exiled"),
                        n: 1,
                    },
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        of: Objects::named("exiled"),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        tapped: false,
                        except: CopyExceptions {
                            power_toughness: Some((5, 5)),
                            set_colors: Some(vec![Color::Black]),
                            set_types: Some(vec![CardType::Creature]),
                            set_subtypes: Some(vec!["Demon".into()]),
                            ..Default::default()
                        },
},
                ),
            ]),
        )
        .with_text("Starscourge — At the beginning of combat on your turn, exile up to one target creature card from a graveyard. If you exiled a card this way, create a token that's a copy of that card, except it's a 5/5 black Demon."),
    )
}
