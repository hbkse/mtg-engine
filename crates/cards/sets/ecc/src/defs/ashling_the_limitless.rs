use crate::helpers::*;
use crate::ids::ASHLING_THE_LIMITLESS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Ashling, the Limitless: Elemental permanent spells you cast from your hand gain evoke {4} as you cast them. (If you cast a spell for its evoke cost, it's sacrificed when it enters.)
// Whenever you sacrifice a nontoken Elemental, create a token that's a copy of it. The token gains haste until end of turn. At the beginning of your next end step, sacrifice it unless you pay {W}{U}{B}{R}{G}.
pub fn card() -> CardDefinition {
    let spells = || {
        ObjectFilter::spell()
            .any_type(&CardType::PERMANENT_TYPES)
            .subtype("Elemental")
            .cast_from_hand()
    };
    let gain = |spells, ability| {
        Ability::Static(StaticAbility::SpellsYouCastHave {
            spells,
            ability: Box::new(ability),
        })
    };
    let [evoke, sacrifice] = Ability::evoke("{4}");
    CardDefinition::creature(
        ASHLING_THE_LIMITLESS,
        "Ashling, the Limitless",
        "{2}{R}",
        &["Elemental", "Sorcerer"],
        2,
        3,
    )
    .legendary()
    // Rule 610.5: gained as the spell is cast.
    .with_ability(gain(spells(), evoke))
    // Rule 607.1: an evoke ability's sacrifice is about its own cost, and
    // only one cost is paid, so a spell with evoke of its own needs no
    // second one.
    .with_ability(gain(
        spells().with_keyword_ability(KeywordAbility::Evoke, false),
        sacrifice,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Sacrificed).by(Who::You).object(
                    ObjectFilter::permanent().subtype("Elemental").token(false),
                ),
            ),
            vec![],
            Effect::seq(vec![
                Effect::CreateTokenCopies { attached_to: None,
                    of: Objects::Triggering,
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                    tapped: false,
                }
                .named("created"),
                Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::step_begins(Step::End, Who::You))),
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Mana {
                            mana: cost("{W}{U}{B}{R}{G}"),
                            life: 0,
                        },
                        then: None,
                        otherwise: Some(Box::new(Effect::sacrifice(Objects::named("created")))),
                    },
                ),
            ]),
        )
        .with_text("Whenever you sacrifice a nontoken Elemental, create a token that's a copy of it. The token gains haste until end of turn. At the beginning of your next end step, sacrifice it unless you pay {W}{U}{B}{R}{G}."),
    )
}
