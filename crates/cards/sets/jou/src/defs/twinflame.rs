use crate::helpers::*;
use crate::ids::TWINFLAME;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Twinflame: Strive — This spell costs {2}{R} more to cast for each target beyond the first.
// Choose any number of target creatures you control. For each of them, create a token that's a copy of that creature, except it has haste. Exile those tokens at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TWINFLAME, "Twinflame", "{1}{R}")
        // Rule 601.2f: determined with the chosen targets.
        .with_ability(Ability::CostsMoreMana {
            mana: cost("{2}{R}"),
            times: Amount::Plus(Box::new(Amount::TargetsChosen), -1),
        })
        .spell(
            vec![TargetSpec::creature().you_control().any_number()],
            Effect::seq(vec![
                Effect::CreateTokenCopies {
                    attached_to: None,
                    tapped: false,
                    of: Objects::EachTarget,
                    count: Amount::Fixed(1),
                    extra: vec![Ability::Keyword(Keyword::Haste)],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                }
                .named("created"),
                // Rule 603.7c: the tokens just created, fixed now.
                at_next_end_step(Effect::exile(Objects::named("created"))),
            ]),
        )
}
