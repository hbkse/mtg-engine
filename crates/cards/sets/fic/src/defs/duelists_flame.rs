use crate::ids::DUELISTS_FLAME;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Duelist's Flame: Until end of turn, target blocked creature you control gets +X/+0 and gains trample and "Whenever this creature deals combat damage to a player, look at that many cards from the top of your library. Exile up to one nonland card from among them and put the rest on the bottom of your library in a random order. You may cast the exiled card without paying its mana cost."
pub fn card() -> CardDefinition {
    CardDefinition::instant(DUELISTS_FLAME, "Duelist's Flame", "{X}{R}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .you_control()
                .with(Predicate::Blocked),
        )],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::X,
                toughness: Amount::Fixed(0),
            },
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            Effect::gain_ability(
                Objects::Target(0),
                Ability::triggered(
                    Trigger::this_deals_combat_damage_to_player(),
                    vec![],
                    Effect::seq(vec![
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::TopOfLibraryAmount(Amount::EventAmount),
                            filter: ObjectFilter::card_in_library().not_type(CardType::Land),
                            min: 0,
                            max: 1,
                            destination: CardDestination::Exile,
                            rest: RestDestination::BottomOfLibraryRandomOrder,
                            together: vec![],
                        }
                        .named("exiled"),
                        // Rule 608.2g: cast while the ability resolves.
                        Effect::may_cast(Objects::named("exiled"), true),
                    ]),
                )
                .with_text("Whenever this creature deals combat damage to a player, look at that many cards from the top of your library. Exile up to one nonland card from among them and put the rest on the bottom of your library in a random order. You may cast the exiled card without paying its mana cost."),
            ),
        ]),
    )
}
