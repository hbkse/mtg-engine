use crate::ids::NASCENT_METAMORPH;
use mtg_engine_core::Name;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nascent Metamorph: Whenever this creature attacks or blocks, target opponent reveals cards from the top of their library until they reveal a creature card. This creature becomes a copy of that card until end of turn. Then that player puts all cards revealed this way on the bottom of their library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NASCENT_METAMORPH, "Nascent Metamorph", "{1}{U}", &["Shapeshifter"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_attacks(),
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: false,
                        blocked: None,
                    },
                ]),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::RevealUntil {
                        player: PlayerRef::Target(0),
                        filter: ObjectFilter::in_zone(FilterZone::Library)
                            .with_type(CardType::Creature),
                        destination: CardDestination::Stay,
                        rest: RestDestination::Stay,
                        count: None,
                        choose: None,
                    }
                    .named("revealed"),
                    Effect::BecomeCopy {
                        what: Objects::This,
                        of: Objects::named("revealed"),
                        except: CopyExceptions::default(),
                        keep_this_ability: false,
                        until_end_of_turn: true,
                    },
                    Effect::PutIntoLibrary {
                        what: Objects::Called(Name::ALL_REVEALED),
                        position: LibraryPosition::BottomInRandomOrder,
                    },
                ]),
            )
            .with_text("Whenever this creature attacks or blocks, target opponent reveals cards from the top of their library until they reveal a creature card. This creature becomes a copy of that card until end of turn. Then that player puts all cards revealed this way on the bottom of their library in a random order."),
        )
}
