use crate::helpers::*;
use crate::ids::THEMBERCHAUD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Themberchaud: Trample
// When Themberchaud enters, he deals X damage to each other creature without flying and each player, where X is the number of Mountains you control.
// You may exert Themberchaud as he attacks. When you do, he gains flying until end of turn. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(THEMBERCHAUD, "Themberchaud", "{4}{R}{R}{R}", &["Dragon"], 5, 5)
        .legendary()
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::when_enters(Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Each(
                        ObjectFilter::creature()
                            .other()
                            .without_keyword(Keyword::Flying),
                    ),
                    DamageTo::Players(PlayerRef::EachPlayer),
                ]),
                amount: count(ObjectFilter::permanent().subtype("Mountain").you_control()),
            })
            .with_text("When Themberchaud enters, he deals X damage to each other creature without flying and each player, where X is the number of Mountains you control."),
        )
        .with_ability(Ability::exert_as_it_attacks())
        // Rules 701.43d / 607.2h: the linked "when you do".
        .with_ability(
            Ability::triggered(
                Trigger::exerted_as_it_attacks(),
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            )
            .with_text("When you do, he gains flying until end of turn."),
        )
}
