use crate::ids::THE_EAGLES_ARE_COMING;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Eagles Are Coming!: Kicker {2}{W}{W} (You may pay an additional {2}{W}{W} as you cast this spell.)
// Choose target creature you own. If this spell was kicked, instead choose any number of target creatures you own. Return each chosen creature to your hand. At the beginning of the next upkeep, create a 4/4 white Bird Soldier creature token with flying for each creature returned to your hand this way.
// Rule 601.2c: kicked, it has only the "any number of targets"; unkicked,
// only the one target. The Bird Soldier is defined here (rule 111.4: the
// effect defines it) because Scryfall's HOB token lists it colorless while
// the card makes a white one.
pub fn card() -> CardDefinition {
    let yours = || TargetSpec::object(ObjectFilter::creature().you_own());
    CardDefinition::instant(THE_EAGLES_ARE_COMING, "The Eagles Are Coming!", "{1}{W}")
        .with_ability(Ability::kicker("{2}{W}{W}"))
        .spell(
            vec![yours().unless_kicked(), yours().any_number().if_kicked()],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::EachTarget).named("returned"),
                Effect::SetX(Amount::named("returned")),
                Effect::delayed(
                    DelayedAt::NextUpkeep,
                    Effect::CreateTokens {
                        player: PlayerRef::Controller,
                        token: Box::new(
                            CardDefinition::creature_token(
                                "Bird Soldier",
                                &[Color::White],
                                &["Bird", "Soldier"],
                                4,
                                4,
                            )
                            .with_keywords(&[Flying]),
                        ),
                        count: Amount::X,
                        tapped: false,
                        counters: vec![],
                        attached_to: None,
                    },
                ),
            ]),
        )
}
