use crate::helpers::*;
use crate::ids::THE_MASTER_FORMED_ANEW;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// The Master, Formed Anew: Body Thief — When you cast this spell, you may exile a creature you control and put a takeover counter on it.
// You may have The Master enter as a copy of a creature card in exile with a takeover counter on it.
pub fn card() -> CardDefinition {
    let takeover = || named("takeover");
    CardDefinition::creature(THE_MASTER_FORMED_ANEW, "The Master, Formed Anew", "{U}{B}", &["Time Lord", "Rogue"], 0, 1)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: creatures_you_control(),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::exile(Objects::named("chosen")).named("exiled"),
                    put_counters(Objects::named("exiled"), takeover(), 1),
                ]),
            )
            .with_text("Body Thief — When you cast this spell, you may exile a creature you control and put a takeover counter on it."),
        )
        // Rules 614.1c / 707.2: any card with a takeover counter, whoever
        // owns it and however it got one.
        .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::card_in_exile()
                .with_type(CardType::Creature)
                .with_counter(takeover()),
            except: CopyExceptions::default(),
            then: None,
        }))
}
