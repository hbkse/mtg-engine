use crate::helpers::{creatures_you_control, mana, token};
use crate::ids::NIKO_LIGHT_OF_HOPE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Niko, Light of Hope: When Niko enters, create two Shard tokens. (They're enchantments with "{2}, Sacrifice this token: Scry 1, then draw a card.")
// {2}, {T}: Exile target nonlegendary creature you control. Shards you control become copies of it until the next end step. Return it to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIKO_LIGHT_OF_HOPE,
        "Niko, Light of Hope",
        "{2}{W}{U}",
        &["Human", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("dsk", token_ids::SHARD), 2),
        )
        .with_text("When Niko enters, create two Shard tokens."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::object(
                creatures_you_control().not_supertype(Supertype::Legendary),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rule 608.2c: "it" is the card in exile from here on.
                // Rule 603.7c: the exiled card follows the target in the
                // delayed ability's objects.
                Effect::delayed(
                    DelayedAt::NextEndStep,
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ),
                // Rules 707.2 / 608.2h / 611.2a: that creature's copiable
                // values as it last existed on the battlefield, until the
                // next end step begins.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::UntilTheNextEndStep,
                    effect: Box::new(Effect::BecomeCopy {
                        what: Objects::Matching(
                            ObjectFilter::permanent().subtype("Shard").you_control(),
                        ),
                        of: Objects::named("exiled"),
                        except: Default::default(),
                        keep_this_ability: false,
                        until_end_of_turn: true,
                    }),
                },
            ]),
        )
        .with_text("{2}, {T}: Exile target nonlegendary creature you control. Shards you control become copies of it until the next end step. Return it to the battlefield under its owner's control at the beginning of the next end step."),
    )
}
