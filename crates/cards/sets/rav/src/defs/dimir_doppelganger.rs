use crate::helpers::*;
use crate::ids::DIMIR_DOPPELGANGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dimir Doppelganger: {1}{U}{B}: Exile target creature card from a graveyard. This creature becomes a copy of that card, except it has this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIMIR_DOPPELGANGER, "Dimir Doppelganger", "{1}{U}{B}", &["Shapeshifter"], 0, 2)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}{B}")],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                )],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::BecomeCopy {
                        what: Objects::This,
                        of: Objects::named("exiled"),
                        except: CopyExceptions::default(),
                        keep_this_ability: true,
                        until_end_of_turn: false,
                    },
                ]),
            )
            .with_text("{1}{U}{B}: Exile target creature card from a graveyard. This creature becomes a copy of that card, except it has this ability."),
        )
}
